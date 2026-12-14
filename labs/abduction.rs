//! Finite abduction under an explicit toy maintenance model.
fn minimal(n: u32, rules: &[u32], forbidden: &[u32]) -> Vec<u32> {
    let mut masks: Vec<u32> = (0..1<<n).collect();
    masks.sort_by_key(|s| s.count_ones());
    let mut found = Vec::new();
    for s in masks {
        if forbidden.iter().any(|b| s & b == *b) || !rules.iter().any(|b| s & b == *b) {
            continue;
        }
        if !found.iter().any(|t| s & t == *t) { found.push(s); }
    }
    found.sort_unstable();
    found
}

fn main() {
    println!("minimal explanation masks: {:?}", minimal(3, &[1,6], &[5]));
}

#[test]
fn all_small_rule_sets() {
    for rm in 0..256 {
        let rules: Vec<u32> = (0..8).filter(|i| rm >> i & 1 != 0).collect();
        for fm in 0..8 {
            let forbidden: Vec<u32> = [3,5,6].into_iter().enumerate()
                .filter_map(|(k,i)| (fm >> k & 1 != 0).then_some(i)).collect();
            let good: Vec<u32> = (0..8).filter(|&s| rules.iter().any(|&i| i|s == s)
                && forbidden.iter().all(|&i| i|s != s)).collect();
            let oracle: Vec<u32> = good.iter().copied().filter(|&s|
                !good.iter().any(|&t| t != s && t|s == s)).collect();
            assert_eq!(minimal(3,&rules,&forbidden),oracle);
        }
    }
}
