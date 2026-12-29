use super::*;

pub(super) struct Clockwork {
    cast: Cast,
}

impl Clockwork {
    pub fn prepare(_house: &Palace) -> EngineResult<Self> {
        Ok(Self { cast: Cast::default() })
    }
}

impl Part for Clockwork {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        self.cast.enter(world, 4)
    }

    fn step(&mut self, _world: &mut World, _see: &mut Seen<'_>) -> EngineResult<()> {
        Ok(())
    }

    fn leave(&mut self, world: &mut World) {
        self.cast.leave(world);
    }
}
