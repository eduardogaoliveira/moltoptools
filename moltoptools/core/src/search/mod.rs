use crate::{Atom, Bond, Residue};
use std::collections::HashSet;

pub fn dfs(res: Residue, start: usize, end: usize, shortest: bool) -> Vec<usize> {
    let n = res.atoms.len();
    assert!(start != end);
    assert!(n > start);
    assert!(n > end);

    let mut open_list: Vec<usize> = vec![start];
    let mut closed_list: Vec<usize> = Vec::new();

    let mut path: Vec<usize> = Vec::new();

    while open_list.len() > 0 {
        let start_atom: &atom = &res.atoms[open_list.pop()];
        let mut l: usize = 0;
        let mut visited: HashSet<usize> = HashSet::new();
        for i in start_atom.bonds {
            let bond: &Bond = &res.bonds[i];
            let target_index: usize = match bond - i {
                Ok(j) => j,
                Err(e) => panic!("Atom {} not found in bond {}", j, i);
            };    
            let target: &Atom = &res.atoms[target_index];
            if target.bonds.len() > 1 {
                open_list.push(target_index); // f_score = 1, else 0
            }
        }
    }

    path
} 