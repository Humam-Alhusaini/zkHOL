use crate::terms::{Term, Variable};
use crate::types::Signature;
use std::collections::{HashMap, HashSet};

impl Variable {
    pub fn fresh(&self, avoid: &HashSet<Variable>) -> Variable {
        todo!()
    }
}

impl Term {
    pub fn substitute(
        &self,
        subst: &HashMap<Variable, Term>,
        sig: &Signature,
    ) -> Result<Term, String> {
        todo!()
    }

    fn substitute_aux(
        &self,
        subst: &HashMap<Variable, Term>,
    ) -> Term {
        match self {
            Term::Var(v) => todo!(),
            Term::Const(_, _) => todo!(),
            Term::App(f, x) => todo!(),
            Term::Abs(v, body) => todo!(),
        }
    }
}