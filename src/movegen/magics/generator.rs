pub(super) fn generate_occupancies(mask: u64) -> Vec<u64> {
    let mut res: Vec<u64> = Vec::with_capacity(1usize << mask.count_ones());
    let mut subset: u64 = 0;
    loop {
        res.push(subset);
        subset = subset.wrapping_sub(mask) & mask;
        if subset == 0 { break }
    }
    res
}