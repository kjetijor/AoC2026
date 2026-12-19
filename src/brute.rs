pub struct MultiProduct<'a, T> {
    pools: &'a [Vec<T>],
    indices: Vec<usize>,
    done: bool
}

impl<'a, T: std::fmt::Debug> MultiProduct<'a, T> {
    pub fn new(pools: &'a [Vec<T>]) -> Self {
        let done = pools.is_empty() || pools.iter().any(|p| p.is_empty());
        Self {
            pools,
            indices: vec![0; pools.len()],
            done
        }
    }
}

impl<'a, T: std::fmt::Debug> Iterator for MultiProduct<'a, T> {
    type Item = Vec<&'a T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None
        }
        let current = self
                .pools
                .iter()
                .zip(&self.indices)
                .map(|(pool,&i)| &pool[i])
                .collect();

        for i in (0..self.pools.len()).rev() {
            self.indices[i] += 1;
            if self.indices[i] < self.pools[i].len() {
                return Some(current)
            }
            self.indices[i] = 0;
        }

        self.done = true;
        Some(current)
    }
}

#[cfg(test)]
mod test {
    use super::MultiProduct;
    #[test]
    fn test_multi_product_empty() {
        let pools: Vec<Vec<u8>> = Vec::new();
        let mut empty = MultiProduct::new(&pools);
        assert!(empty.next().is_none())
    }

    #[test]
    fn test_multi_product() {
        let pools = vec![vec!['a', 'b'], vec!['c', 'd']];
        let mut mp = MultiProduct::new(&pools);
        for res in [
            vec![&'a', &'c'],
            vec![&'a', &'d'],
            vec![&'b', &'c'],
            vec![&'b', &'d']
        ] {
            assert_eq!(mp.next(), Some(res));
        }
    }
}