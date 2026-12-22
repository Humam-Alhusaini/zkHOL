use crate::terms::{Term, Variable};
use crate::types::Signature;
use std::collections::{HashMap, HashSet};

impl Variable {
    pub fn fresh(&self, avoid: &HashSet<Variable>) -> Variable {
        let mut v = self.clone();

        while avoid.contains(&v) {
            v.name.push('\'');
        }

        v
    }
}

impl Term {
    pub fn substitute(
        &self,
        subst: &HashMap<Variable, Term>,
        sig: &Signature,
    ) -> Result<Term, String> {
        for (v, t) in subst {
            if v.ty != t.type_of(sig)? {
                return Err("Substitution type mismatch".into());
            }
        }

        Ok(self.substitute_aux(subst))
    }

    fn substitute_aux(&self, subst: &HashMap<Variable, Term>) -> Term {
        match self {
            Term::Var(v) => {
                subst.get(v).cloned().unwrap_or_else(|| self.clone())
            }

            Term::Const(_, _) => self.clone(),

            Term::App(f, x) => Term::app(
                f.substitute_aux(subst),
                x.substitute_aux(subst),
            ),

            Term::Abs(v, body) => {
                let mut subst = subst.clone();
                subst.remove(v);

                let capture = subst.iter().any(|(x, t)| {
                    body.is_free(x) && t.is_free(v)
                });

                if capture {
                    let mut avoid = body.free_vars();
                    avoid.extend(subst.keys().cloned());
                    avoid.extend(subst.values().flat_map(Term::free_vars));

                    let fresh = v.fresh(&avoid);

                    subst.insert(v.clone(), Term::Var(fresh.clone()));

                    Term::abs(fresh, body.substitute_aux(&subst))
                } else {
                    Term::abs(v.clone(), body.substitute_aux(&subst))
                }
            }
        }
    }
}