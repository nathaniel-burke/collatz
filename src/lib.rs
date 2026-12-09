use std::{u128};
use std::collections::HashMap;
use serde::{Deserialize, Serialize};


#[derive(Debug, Hash, Eq, PartialEq, Clone, Copy, PartialOrd, Ord, Deserialize, Serialize)]
pub struct CollatzNumber {
    pub value: u128,
    pub max: u128,
    pub iterations: u32,
}

impl CollatzNumber {
    pub fn new(value: u128, max: u128, iterations: u32) -> Self {
        CollatzNumber { value, max, iterations }
    }

    pub fn next(num: u128) -> u128 {
        if num % 2 == 0 {
            num / 2
        } else {
            3 * num + 1
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CollatzCollection {
    pub numbers: HashMap<u128, CollatzNumber>,
    pub max_allowed: u128,
}

impl CollatzCollection {
    pub fn new(max_allowed: u128) -> Self {
        CollatzCollection {
            numbers: HashMap::new(),
            max_allowed,
        }
    }

    pub fn add(&mut self, number: CollatzNumber) {
        self.numbers.insert(number.value, number);
    }

    pub fn contains(&self, number: u128) -> bool {
        let odd = number >> number.trailing_zeros(); // Divide number by 2 until it becomes odd
        self.numbers.contains_key(&odd)
    }

    pub fn get(&mut self, number: &u128) -> Option<CollatzNumber> {
        let odd = *number >> number.trailing_zeros(); // Divide number by 2 until it becomes odd
        if let Some(collatz_number) = self.numbers.get(&odd) {
            Some(*collatz_number)
        } else {
            Some(self.process_collatz_number(*number))
        }
    }

    pub fn process_collatz_number(&mut self, n: u128) -> CollatzNumber {
        let mut m = n;
        let mut max = n;
        let mut iterations = 0;
        while m.count_ones() > 1 {
            m = CollatzNumber::next(m);
            if m > max {
                max = m;
            }
            iterations += 1 + m.trailing_zeros() as u32;
            m >>= m.trailing_zeros(); // Divide m by 2 until it becomes odd
        }
        iterations += m.trailing_zeros() as u32; // Add the number of trailing zeros to the iterations
        let collatz_number = CollatzNumber { value: n, max, iterations };
        self.add(collatz_number);
        collatz_number
    }

    pub fn process_collatz(&mut self) {
        for n in 1..= self.max_allowed {
            if !self.contains(n) {
                self.process_collatz_number(n);
            }
        }
    }
}