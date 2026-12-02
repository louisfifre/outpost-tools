use crate::settings::grouped;

const OPENS_FOR: [&[usize]; 7] = [
    &[1, 2],
    &[1],
    &[0, 2],
    &[0],
    &[0],
    &[0],
    &[1, 3],
];

pub fn groups_for(view: usize) -> &'static [usize] {
    OPENS_FOR.get(view).copied().unwrap_or(&[])
}

pub fn visible(only: bool, view: usize) -> [Vec<usize>; 5] {
    let mut all = grouped();
    if only {
        let keep = groups_for(view);
        for (g, members) in all.iter_mut().enumerate() {
            if !keep.contains(&g) {
                members.clear();
            }
        }
    }
    all
}

pub fn list_key(only: bool, view: usize) -> Option<usize> {
    only.then_some(view)
}
