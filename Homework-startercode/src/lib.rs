use std::collections::HashMap;

// ========================
// Part 1
// ========================

/// Returns the first `n` Fibonacci numbers.
pub fn fib(n: u32) -> Vec<u32> {
    let mut out = Vec::new();

    if n == 0 {
        return out;
    }
    out.push(0);

    if n == 1 {
        return out;
    }
    out.push(1);

    for i in 2..n {
        let next = out[(i - 1) as usize] + out[(i - 2) as usize];
        out.push(next);
    }

    out
}

/// Returns true if `n` is a palindrome.
pub fn is_palindrome(n: u32) -> bool {
    let s = n.to_string();
    s.chars().rev().collect::<String>() == s
}

/// Returns the nth largest element, treating duplicates independently.
pub fn nthmax(n: usize, a: &[i32]) -> Option<i32> {
    if a.is_empty() {
        return None;
    }
    let mut v = a.to_vec();
    v.sort_by(|a, b| b.cmp(a)); // descending

    v.get(n).copied()
}

/// Returns the most frequent character as a 1-char String.
pub fn freq(s: &str) -> String {
    if s.is_empty() {
        return "".into();
    }

    let mut counts: HashMap<char, u32> = HashMap::new();
    for c in s.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    let mut best_char = '\0';
    let mut best_count = 0;

    for (c, count) in counts {
        if count > best_count {
            best_count = count;
            best_char = c;
        }
    }

    best_char.to_string()
}

/// Zips two slices into a HashMap. Must have equal length.
pub fn zip_hash(
    arr1: &[String],
    arr2: &[String],
) -> Option<HashMap<String, String>> {
    if arr1.len() != arr2.len() {
        return None;
    }

    let mut map = HashMap::new();
    for i in 0..arr1.len() {
        map.insert(arr1[i].clone(), arr2[i].clone());
    }

    Some(map)
}

/// Converts a HashMap into a Vec<(key,value)> sorted by key.
pub fn hash_to_array(
    map: &HashMap<String, String>,
) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> =
        map.iter().map(|(k, v)| (k.clone(), v.clone())).collect();

    v.sort_by(|a, b| a.0.cmp(&b.0));

    v
}

// ========================
// Part 2: PhoneBook
// ========================

#[derive(Debug, Clone)]
pub struct PhoneEntry {
    pub name: String,
    pub number: String,
    pub is_listed: bool,
}

#[derive(Debug, Default)]
pub struct PhoneBook {
    pub entries: Vec<PhoneEntry>,
}

impl PhoneBook {
    pub fn new() -> Self {
        Self { entries: Vec::new() }
    }

    fn valid_number(num: &str) -> bool {
        let parts: Vec<&str> = num.split('-').collect();
        if parts.len() != 3 {
            return false;
        }

        parts[0].len() == 3
            && parts[1].len() == 3
            && parts[2].len() == 4
            && parts.iter().all(|p| p.chars().all(|c| c.is_ascii_digit()))
    }

    pub fn add(
        &mut self,
        name: String,
        number: String,
        is_listed: bool,
    ) -> bool {
        // Rule 1: name must be unique
        if self.entries.iter().any(|e| e.name == name) {
            return false;
        }

        // Rule 2: number format must match NNN-NNN-NNNN
        if !Self::valid_number(&number) {
            return false;
        }

        // Rule 3: number listed at most once
        if is_listed {
            if self.entries.iter().any(|e| e.number == number && e.is_listed) {
                return false;
            }
        }

        self.entries.push(PhoneEntry {
            name,
            number,
            is_listed,
        });
        true
    }

    /// Lookup name, return number only if listed.
    pub fn lookup(&self, name: &str) -> Option<String> {
        self.entries
            .iter()
            .find(|e| e.name == name && e.is_listed)
            .map(|e| e.number.clone())
    }

    /// Reverse lookup: number → name, only if listed.
    pub fn lookup_by_num(&self, num: &str) -> Option<String> {
        self.entries
            .iter()
            .find(|e| e.number == num && e.is_listed)
            .map(|e| e.name.clone())
    }

    /// Return all names (listed or not) where the number starts with the area code.
    pub fn names_by_ac(&self, areacode: &str) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| e.number.starts_with(areacode))
            .map(|e| e.name.clone())
            .collect()
    }
}
