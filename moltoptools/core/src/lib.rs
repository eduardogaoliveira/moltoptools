pub mod geom;

use geom::Point;
use nalgebra::Vector3;
use std::ops::Sub;

pub struct Atom {
    index: usize,
    element: String,
    pos: Point,
    bonds: Vec<usize>,
    chain: usize,
    residue: usize
}

impl Atom {
    pub fn new(
        index: usize,
        element: &str,
        pos: Point,
        bonds: Vec<usize>,
        chain: usize,
        residue: usize
    ) -> Self {
        Self {
            index: index,
            element: element.to_string(),
            pos: pos,
            bonds: bonds,
            chain: chain,
            residue: residue
        }
    }

    pub fn translate(&mut self, offset: Vector3<f32>) {
        self.pos.translate(offset);
    }
}

pub struct Bond {
    index: usize,
    a: usize,
    b: usize
}

impl Bond {
    pub fn new(
        index: usize,
        a: usize,
        b: usize
    ) -> Self {
        Self {
            index: index,
            a: a,
            b: b
        }
    }
}

impl Sub<usize> for &Bond {
    type Output = Result<usize, &'static str>;

    fn sub(self, a: usize) -> Self::Output {
        if a == self.a {
            Ok(self.b)
        } else if a == self.b {
            Ok(self.a)
        } else {
            Err("Required atom not found in bond")
        }
    }
}

pub struct Residue {
    index: usize,
    atoms: Vec<Atom>,
    bonds: Vec<Bond>,
    chain: usize
}

impl Residue {
    pub fn new(
        index: usize,
        chain: usize
    ) -> Self {
        Self {
            index: index,
            atoms: Vec::new(),
            bonds: Vec::new(),
            chain: chain
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_atom_constructor() {
        let _atom = Atom::new(0, "H", Point::empty(), vec![], 0, 0);
    }

    #[test]
    fn test_bond_constructor() {
        let _bond = Bond::new(0, 0, 0);
    }

    #[test]
    fn test_residue_constructor() {
        let _res = Residue::new(0, 0);
    }

    #[test]
    fn test_atom_translation() {
        let mut atom = Atom::new(0, "H", Point::empty(), vec![], 0, 0);
        atom.translate(Vector3::new(0., 1., 2.));
        assert!(atom.pos.x == 0_f32);
        assert!(atom.pos.y == 1_f32);
        assert!(atom.pos.z == 2_f32);
    }

    #[test]
    fn test_bond_sub() {
        let bond = Bond::new(0, 1, 0);
        assert!(&bond - 0 == Ok(1));
        assert!(&bond - 1 == Ok(0));
    }
}
