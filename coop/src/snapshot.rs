//! One atomic relay state, including late joins and resyncs. A worker owns
//! the typed snapshot while encoding/decoding it, never the live simulation.
use super::{CoopError, SnapshotWire};
use data_encoding::BASE64;
use miniz_oxide::{deflate::compress_to_vec_zlib, inflate::decompress_to_vec_zlib_with_limit};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use std::sync::mpsc::{self, Receiver, TryRecvError};

// gamehub counts the whole text frame. Reserve space for its JSON wrapper.
const MAX_TEXT: usize = (1 << 20) - 128;
const MAX_WORLD: usize = 16 << 20;

pub(super) fn pack<S: Serialize>(world: SnapshotWire<S>) -> Result<Value, CoopError> {
    let bytes = serde_json::to_vec(&world)?;
    if bytes.len() > MAX_WORLD {
        return Err(CoopError("world exceeds the co-op memory limit".into()));
    }
    let compressed = compress_to_vec_zlib(&bytes, 1);
    if BASE64.encode_len(compressed.len()) > MAX_TEXT {
        return Err(CoopError("world exceeds the co-op relay limit".into()));
    }
    Ok(Value::String(BASE64.encode(&compressed)))
}

pub(super) fn unpack<S: DeserializeOwned>(data: Value) -> Result<SnapshotWire<S>, CoopError> {
    let bad = || CoopError("invalid co-op world snapshot".into());
    let text = data
        .as_str()
        .filter(|s| s.len() <= MAX_TEXT)
        .ok_or_else(bad)?;
    let compressed = BASE64.decode(text.as_bytes()).map_err(|_| bad())?;
    let bytes = decompress_to_vec_zlib_with_limit(&compressed, MAX_WORLD).map_err(|_| bad())?;
    Ok(serde_json::from_slice(&bytes)?)
}

/// A single in-flight snapshot per direction. Dropping the receiver cancels
/// delivery on disconnect. Tiny worlds in synchronous simulations need no thread.
pub(super) struct Job<T>(Receiver<Result<T, CoopError>>);

impl<T: Send + 'static> Job<T> {
    pub fn start(
        init: fn(),
        work: impl FnOnce() -> Result<T, CoopError> + Send + 'static,
    ) -> Result<Self, CoopError> {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("co-op snapshot".into())
            .spawn(move || {
                init();
                let _ = tx.send(work());
            })
            .map_err(|e| CoopError(e.to_string()))?;
        Ok(Self(rx))
    }

    pub fn poll(&self) -> Option<Result<T, CoopError>> {
        match self.0.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                Some(Err(CoopError("co-op snapshot worker stopped".into())))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_relay_state_round_trips_and_rejects_bad_data() {
        let data = pack(SnapshotWire {
            tick: 19,
            snapshot: vec!["a"; 64],
        })
        .unwrap();
        assert!(data.is_string());
        let snap = unpack::<Vec<String>>(data).unwrap();
        assert_eq!(snap.tick, 19);
        assert_eq!(snap.snapshot, vec!["a"; 64]);
        for bad in [Value::Null, Value::from("???"), Value::from("AAAA")] {
            assert!(unpack::<String>(bad).is_err());
        }
        let source = include_str!("lib.rs");
        assert_eq!(source.matches(".set_state(").count(), 1);
        assert!(!source.contains("from_value::<SnapshotWire"));
    }
}
