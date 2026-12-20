
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Type {
    Var(String),
    App(String, Vec<Type>),
}

impl Type {
    pub fn var(name: &str) -> Self { Type::Var(name.into()) }

    pub fn bool() -> Self { Type::App("bool".into(), vec![]) }

    pub fn function(domain: Type, codomain: Type) -> Self { Type::App("fun".into(), vec![domain, codomain]) }

    pub fn is_bool(&self) -> bool { 
        match self {
        Type::App(name, args) if name == "bool" && args.len() == 0 => true,
        _ => false
        }
    }

    pub fn is_function(&self) -> bool {
        match self {
            Type::App(name, args) if name == "fun" && args.len() == 2 => true,
            _ => false,
        }
    }

    pub fn as_function(&self) -> Option<(&Type, &Type)> {
    match self {
        Type::App(name, args) if name == "fun" => match args.as_slice() {
            [domain, codomain] => Some((domain, codomain)),
            _ => None,
        },
        _ => None,
        }
    }
}


use std::{collections::{HashMap, HashSet}, usize};

pub struct Signature {
    operators: HashMap<String, usize>,
    constants: HashMap<String, Type>,
}

impl Signature {
    pub fn new() -> Self {
        let mut new_op : HashMap<String, usize> = HashMap::new();
        new_op.insert("bool".into(), 0);
        new_op.insert("fun".into(), 2);

        let mut new_consts : HashMap<String, Type> = HashMap::new();
        new_consts.insert("equal".into(),Type::function(Type::var("Alpha"), Type::function(Type::var(("Alpha")), Type::bool())));


        Signature {
            operators: new_op,
            constants: new_consts
        }
    }

    pub fn well_formed(&self, ty: &Type) -> bool {
        match ty {
            Type::Var(_) => true,
            Type::App(name, args) => self.operators
                .get(name)
                .is_some_and(|&size| {
                    args.len() == size
                        && args.iter().all(|ty| self.well_formed(ty))
                }),
        }
    }

    pub fn declare_operator(&mut self, name: &str, arity: usize) -> Result<(), String> {
        if self.operators.contains_key(name) {
            return Err(format!("Operator '{name}' already declared"));
        }

        self.operators.insert(name.into(), arity);
        Ok(())
    }

    pub fn declare_constant(&mut self, name: &str, ty: Type) -> Result<(), String> {
        if self.constants.contains_key(name) {
            return Err(format!("Operator '{name}' already declared"));
        }

        self.constants.insert(name.into(), ty);
        Ok(())
    }

    pub fn lookup_constant(&self, name: &str) -> Option<&Type> {
        self.constants.get(name)
    }

}

impl Type {
    pub fn type_vars(&self) -> HashSet<String> {
        let mut ret = HashSet::new();

        match self {
            Type::Var(name) => {
                ret.insert(name.clone());
            }
            Type::App(_, args) => {
                ret.extend(args.iter().flat_map(|ty| ty.type_vars()));
            }
        }
        ret
    }

    fn match_type(
        &self,
        general: &Type,
        subst: &mut HashMap<String, Type>,
    ) -> bool {
        match (self, general) {
            (_, Type::Var(name)) => {
                // If already bound, check consistency.
                // Otherwise bind name to self.
                match subst.get(name) {
                    Some(ty) => self == ty,
                    None => {
                        subst.insert(name.clone(), self.clone());
                        true
                    }
            }
            }

            (Type::App(f, xs), Type::App(g, ys)) => {
                // Check operator names and arities.
                // Recursively match corresponding arguments 
                f == g && xs.len() == ys.len()
                && xs.iter()
                    .zip(ys.iter())
                    .all(|(x, y)| x.match_type(y, subst))
            }

            _ => false,
    }
}

    pub fn is_instance_of(&self, general: &Type) -> bool {
        let mut subst = HashMap::new();

        self.match_type(general, &mut subst)
    }

    pub fn substitute(&self, subst: &HashMap<String, Type>) -> Self {
        match self {
            Type::Var(name) => subst.get(name).cloned().unwrap_or_else(|| self.clone()),
            Type::App(name, args) => Type::App(
                name.clone(),
                args.iter().map(|ty| ty.substitute(subst)).collect(),
            ),
        }
    }

}
