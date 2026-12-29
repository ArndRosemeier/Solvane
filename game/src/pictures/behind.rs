//! What a painter never painted: the land behind the near things of a
//! picture. Whoever flies into it looks past them, so what is hidden there is
//! grown in from beside them, its colours and how near it is.

/// A picture's paint (linear) and how near each spot of it is, 0 to 1.
pub struct Painted {
    pub size: [usize; 2],
    pub color: Vec<[f32; 3]>,
    pub near: Vec<f32>,
}

/// So much nearer than the land round about, a thing stands in front of it.
const STANDS: f32 = 0.09;
/// How far round about, of the picture's width.
const ROUND: f32 = 0.10;

/// The same picture without its near things.
pub fn behind(p: &Painted) -> Painted {
    let [w, h] = p.size;
    let round = ((ROUND * w as f32) as usize).max(1);
    let low = across(&across(&p.near, w, round, least), w, round / 2, mean);
    let bare: Vec<bool> = p.near.iter().zip(&low).map(|(n, l)| n - l < STANDS).collect();
    let four: Vec<[f32; 4]> = p.color.iter().zip(&p.near).map(|(c, n)| [c[0], c[1], c[2], *n]).collect();
    let soft = grown(&four, &bare, [w, h]);
    let beside = nearest(&bare, [w, h]);
    let mut out = Painted { size: p.size, color: p.color.clone(), near: p.near.clone() };
    for i in (0..w * h).filter(|i| !bare[*i]) {
        let (at, edge) = ([i % w, i / w], [beside[i] % w, beside[i] / w]);
        // The land goes on behind the edge as it came up to it.
        let on = |k: usize| (2 * edge[k]).abs_diff(at[k]).min(p.size[k] - 1);
        let mirror = on(1) * w + on(0);
        let off = (at[0] as f32 - edge[0] as f32).hypot(at[1] as f32 - edge[1] as f32);
        let share = if bare[mirror] { 0.75 * (-off / (0.3 * w as f32)).exp() } else { 0. };
        for k in 0..3 {
            out.color[i][k] = soft[i][k] + (p.color[mirror][k] - soft[i][k]) * share;
        }
        out.near[i] = soft[i][3].min(p.near[i]);
    }
    out
}

fn least(window: &[f32]) -> f32 {
    window.iter().copied().fold(f32::MAX, f32::min)
}

fn mean(window: &[f32]) -> f32 {
    window.iter().sum::<f32>() / window.len() as f32
}

/// `of` the window `r` to each side, along the rows and then the columns.
fn across(map: &[f32], w: usize, r: usize, of: fn(&[f32]) -> f32) -> Vec<f32> {
    let along = |map: &[f32], w: usize| -> Vec<f32> {
        let h = map.len() / w;
        let mut turned = vec![0.; map.len()];
        for (y, row) in map.chunks_exact(w).enumerate() {
            for x in 0..w {
                turned[x * h + y] = of(&row[x.saturating_sub(r)..(x + r + 1).min(w)]);
            }
        }
        turned
    };
    along(&along(map, w), map.len() / w)
}

/// The bare spots' values, spread softly over all the others: each level
/// half as fine as the one before fills what that one could not.
fn grown(of: &[[f32; 4]], bare: &[bool], [w, h]: [usize; 2]) -> Vec<[f32; 4]> {
    let sums: Vec<[f32; 5]> =
        of.iter().zip(bare).map(|(c, b)| if *b { [c[0], c[1], c[2], c[3], 1.] } else { [0.; 5] }).collect();
    level(&sums, [w, h])
}

fn level(sums: &[[f32; 5]], [w, h]: [usize; 2]) -> Vec<[f32; 4]> {
    let own = |s: &[f32; 5]| [0, 1, 2, 3].map(|k| s[k] / s[4].max(1e-6));
    if w <= 2 && h <= 2 {
        let all = sums.iter().fold([0.; 5], |a, s| [0, 1, 2, 3, 4].map(|k| a[k] + s[k]));
        return vec![own(&all); sums.len()];
    }
    let half = [w.div_ceil(2), h.div_ceil(2)];
    let mut coarse = vec![[0f32; 5]; half[0] * half[1]];
    for (i, s) in sums.iter().enumerate() {
        let c = &mut coarse[i / w / 2 * half[0] + i % w / 2];
        (0..5).for_each(|k| c[k] += 0.25 * s[k]);
    }
    let under = level(&coarse, half);
    let from = |x: usize, y: usize| {
        let at = |v: usize, n: usize| {
            let v = (v as f32 * 0.5 - 0.25).clamp(0., (n - 1) as f32);
            (v as usize, (v as usize + 1).min(n - 1), v.fract())
        };
        let ((x0, x1, fx), (y0, y1, fy)) = (at(x, half[0]), at(y, half[1]));
        [0, 1, 2, 3].map(|k| {
            let v = |x: usize, y: usize| under[y * half[0] + x][k];
            (v(x0, y0) * (1. - fx) + v(x1, y0) * fx) * (1. - fy) + (v(x0, y1) * (1. - fx) + v(x1, y1) * fx) * fy
        })
    };
    let fill = |(i, s): (usize, &[f32; 5])| {
        let (soft, mine, share) = (from(i % w, i / w), own(s), (3. * s[4]).min(1.));
        [0, 1, 2, 3].map(|k| soft[k] + (mine[k] - soft[k]) * share)
    };
    sums.iter().enumerate().map(fill).collect()
}

/// For every spot the bare one next to it (itself, if it is bare).
fn nearest(bare: &[bool], [w, h]: [usize; 2]) -> Vec<usize> {
    let mut at: Vec<Option<usize>> = bare.iter().enumerate().map(|(i, b)| b.then_some(i)).collect();
    let off = |i: usize, j: usize| (i % w).abs_diff(j % w).pow(2) + (i / w).abs_diff(j / w).pow(2);
    let mut look = |i: usize, dx: isize, dy: isize| {
        let (x, y) = ((i % w) as isize + dx, (i / w) as isize + dy);
        if x < 0 || y < 0 || x >= w as isize || y >= h as isize {
            return;
        }
        if let Some(j) = at[y as usize * w + x as usize] {
            if at[i].is_none_or(|own| off(i, j) < off(i, own)) {
                at[i] = Some(j);
            }
        }
    };
    // Down the picture and up again, each row there and back.
    for i in 0..w * h {
        [(-1, 0), (-1, -1), (0, -1), (1, -1)].iter().for_each(|(x, y)| look(i, *x, *y));
        if i % w == w - 1 {
            (i + 1 - w..=i).rev().for_each(|i| look(i, 1, 0));
        }
    }
    for i in (0..w * h).rev() {
        [(1, 0), (1, 1), (0, 1), (-1, 1)].iter().for_each(|(x, y)| look(i, *x, *y));
        if i % w == 0 {
            (i..i + w).for_each(|i| look(i, -1, 0));
        }
    }
    at.into_iter().enumerate().map(|(i, j)| j.unwrap_or(i)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_post_before_the_sky_goes_and_the_sky_goes_on_behind_it() {
        let [w, h] = [60, 24];
        let post = |i: usize| (28..32).contains(&(i % w)) && i / w > 6;
        let sky = |i: usize| [0.1, 0.2 + 0.01 * (i / w) as f32, 0.7];
        let of = Painted {
            size: [w, h],
            color: (0..w * h).map(|i| if post(i) { [0.9, 0., 0.] } else { sky(i) }).collect(),
            near: (0..w * h).map(|i| if post(i) { 0.9 } else { 0.05 }).collect(),
        };
        let bare = behind(&of);
        for i in 0..w * h {
            assert!(bare.near[i] < 0.06, "still something near at {} {}", i % w, i / w);
            let off = (0..3).map(|k| (bare.color[i][k] - sky(i)[k]).abs()).fold(0., f32::max);
            assert!(off < 0.12, "{:?} at {} {}", bare.color[i], i % w, i / w);
        }
    }
}
