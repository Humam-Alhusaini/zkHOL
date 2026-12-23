use crate::{
    terms::{Term, Variable},
    theorem::{
        Theorem, abs, assume, beta, deduct_antisym,
        eq_mp, mk_comb, refl, trans,
    },
    types::Signature,
};

pub enum Step {
    Refl(Term),
    Trans(usize, usize),
    Beta(Term),
    Assume(Term),
    EqMp(usize, usize),
    Abs(Variable, usize),
    MkComb(usize, usize),
    DeductAntisym(usize, usize),
}

pub struct Proof {
    pub steps: Vec<Step>,
}

impl Proof {
    pub fn check(&self, sig: &Signature) -> Result<Theorem, String> {
        let mut proven: Vec<Theorem> = Vec::new();

        for step in &self.steps {
            let get = |i: &usize| {
                proven.get(*i).ok_or("Invalid theorem index")
            };

            let theorem = match step {
                Step::Refl(t) => refl(t.clone(), sig)?,

                Step::Trans(i, j) => trans(get(i)?, get(j)?, sig)?,

                Step::Beta(t) => beta(t.clone(), sig)?,

                Step::Assume(p) => assume(p.clone(), sig)?,

                Step::EqMp(i, j) => eq_mp(get(i)?, get(j)?)?,

                Step::Abs(v, i) => abs(v.clone(), get(i)?, sig)?,

                Step::MkComb(i, j) => mk_comb(get(i)?, get(j)?, sig)?,

                Step::DeductAntisym(i, j) => {
                    deduct_antisym(get(i)?, get(j)?, sig)?
                }
            };

            proven.push(theorem);
        }

        proven.pop().ok_or("Empty proof".into())
    }
}