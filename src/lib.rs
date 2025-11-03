struct Pascal {
    rows: Vec<Vec<usize>>,
}

impl Pascal {
    fn new(height: usize) -> Self {
        let mut pascal_vec: Vec<Vec<usize>> = Vec::with_capacity(height + 1);
        pascal_vec.push(vec![1]);
        pascal_vec.push(vec![1, 1]);
        for n in 2..=height {
            let mut row = Vec::with_capacity(n + 1);
            for r in 0..=n {
                let value = if (n == r) || (r == 0) {
                    1
                } else {
                    pascal_vec[n - 1][r - 1] + pascal_vec[n - 1][r]
                };
                row.push(value);
            }
            pascal_vec.push(row);
        }
        Self { rows: pascal_vec }
    }
}

trait Bitvector {
    fn rank1(index: usize) -> usize;
    fn select1(index: usize) -> usize;
}

struct BlockInfo {
    k: u8,
    j: u32,
}

struct RrrBitvector<'a> {
    rrr_block_size: u32,
    superblock_size: u32,
    internal_vec: Vec<u64>,
    internal_pascal_triangle: &'a Pascal,
}

impl<'a> RrrBitvector<'a> {
    fn new(num: u64, rrr_block_size: u32, superblock_size: u32) -> Self {
        let mut internal_num = num;
        const BASE_NUM: u32 = 2;
        let masking_bit: u64 = (BASE_NUM.pow(rrr_block_size as u32) - 1) as u64;
        let num_of_bits_in_num = num
            .checked_ilog2()
            .map(|v| v + 1)
            .expect("log2({num}) failed for some reason");

        // not converting it to float then using math ceil because apparantly thats not the best
        // because of floating point error and stuff
        let size_of_internal_vec = num_of_bits_in_num / rrr_block_size
            + u32::from(num_of_bits_in_num % rrr_block_size != 0);
        let mut rrr_bv = RrrBitvector {
            rrr_block_size,
            superblock_size,
            internal_vec: Vec::with_capacity(size_of_internal_vec as usize),
            internal_pascal_triangle: Pascal::new(rrr_block_size as usize),
        };

        for _ in 0..size_of_internal_vec {
            let curr_rrr_block = internal_num & masking_bit;
            internal_num = internal_num >> rrr_block_size;
            rrr_bv.internal_vec.push(curr_rrr_block);
        }

        println!("{:?}", &rrr_bv.internal_vec);
        return rrr_bv;
    }

    fn get_internal_rrr_block_at(&self, index: usize) -> u64 {
        return self.internal_vec[self.internal_vec.len() - index - 1];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correctly_generates_pascal_triangle() {
        let mut pascal_triangle: Vec<Vec<usize>> = Pascal::new(2);
        let right_val: Vec<Vec<usize>> = vec![vec![1], vec![1, 1], vec![1, 2, 1]];
        assert_eq!(pascal_triangle, right_val);
    }

    #[test]
    fn correctly_gives_rrr_pair() {
        let rrr_bitvector = RrrBitvector::new(214, 4, 10);
        let internal_representation = rrr_bitvector.get_internal_rrr_block_at(0);
        assert_eq!(internal_representation, 13);
    }
}
