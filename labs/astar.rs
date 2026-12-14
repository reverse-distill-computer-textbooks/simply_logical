//! Finite directed routing with nonnegative edge costs.
use std::{cmp::Reverse, collections::BinaryHeap};
type Graph = [Vec<(usize, u32)>; 4];

fn astar(g: &Graph, h: [u32; 4]) -> Option<u32> {
    let mut best = [u32::MAX; 4];
    best[0] = 0;
    let mut q = BinaryHeap::from([Reverse((h[0], 0, 0))]);
    while let Some(Reverse((_, cost, u))) = q.pop() {
        if cost != best[u] { continue; }
        if u == 3 { return Some(cost); }
        for &(v, weight) in &g[u] {
            let new = cost + weight;
            if new < best[v] {
                best[v] = new;
                q.push(Reverse((new + h[v], new, v)));
            }
        }
    }
    None
}

fn main() {
    let g = [vec![(1,4),(2,1)],vec![(3,4)],vec![(1,1),(3,8)],vec![]];
    println!("minimum maintenance route cost: {}", astar(&g,[0,0,5,0]).unwrap());
}

#[cfg(test)]
fn oracle(g: &Graph, start: usize) -> Option<u32> {
    let mut dist = [u32::MAX;4];
    dist[start] = 0;
    let mut done = [false;4];
    for _ in 0..4 {
        let n = (0..4).filter(|&i| !done[i]).min_by_key(|&i| dist[i]).unwrap();
        done[n] = true;
        for &(v,w) in &g[n] {
            dist[v] = dist[v].min(dist[n].saturating_add(w));
        }
    }
    (dist[3] != u32::MAX).then_some(dist[3])
}

#[test]
fn all_subgraphs() {
    let edges = [(0,1,4),(0,2,1),(2,1,1),(1,3,4),(2,3,8),(1,2,0),(3,0,2)];
    for mask in 0..128 {
        let mut g: Graph = Default::default();
        for (i,&(u,v,w)) in edges.iter().enumerate() {
            if mask >> i & 1 != 0 { g[u].push((v,w)); }
        }
        let exact: [Option<u32>;4] = std::array::from_fn(|s| oracle(&g,s));
        for hide in 0..8 {
            let h = std::array::from_fn(|i| if hide >> i & 1 == 0 { exact[i].unwrap_or(0) } else { 0 });
            assert_eq!(astar(&g,h), exact[0]);
        }
    }
    let g = [vec![(1,4),(2,1)],vec![(3,4)],vec![(1,1),(3,8)],vec![]];
    assert_eq!(astar(&g,[0,0,5,0]),Some(6));
}
