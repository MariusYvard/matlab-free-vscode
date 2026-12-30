//! Value and handle class declarations and dispatch. Registration never executes user
//! code. Method bodies share the normal function stack, budget and rollback.
use super::*;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Default, PartialEq)]
enum Access {
    #[default]
    Public,
    Protected,
    Private,
    Listed(usize),
}

#[derive(Clone, Copy, Default)]
struct Attributes {
    read: Access,
    write: Access,
    constant: bool,
    dependent: bool,
    static_method: bool,
    hidden: bool,
    abstract_member: bool,
    sealed: bool,
}

#[derive(Clone, Copy)]
enum Validator {
    Finite,
    Real,
    Nonempty,
    Nonzero,
    Integer,
    Positive,
    Negative,
    Nonpositive,
    Nonnegative,
    NonNan,
    Numeric,
    Vector,
    ScalarOrEmpty,
    Range {
        lower: f64,
        upper: f64,
        open_left: bool,
        open_right: bool,
    },
}
impl Validator {
    fn parse(name: &str) -> Result<Self> {
        Ok(match name {
            "mustBeFinite" => Self::Finite,
            "mustBeReal" => Self::Real,
            "mustBeNonempty" => Self::Nonempty,
            "mustBeNonzero" => Self::Nonzero,
            "mustBeInteger" => Self::Integer,
            "mustBePositive" => Self::Positive,
            "mustBeNegative" => Self::Negative,
            "mustBeNonpositive" => Self::Nonpositive,
            "mustBeNonnegative" => Self::Nonnegative,
            "mustBeNonNan" => Self::NonNan,
            "mustBeNumeric" => Self::Numeric,
            "mustBeVector" => Self::Vector,
            "mustBeScalarOrEmpty" => Self::ScalarOrEmpty,
            _ => {
                return Err(format!(
                    "Validateur de propriété non pris en charge · {name}"
                ))
            }
        })
    }
    fn accepts(self, v: &V) -> bool {
        let (r, c) = v.shape();
        match self {
            Self::Nonempty => return r * c != 0,
            Self::ScalarOrEmpty => return r * c <= 1,
            Self::Vector => return !matches!(v, V::Tensor(..)) && (r == 1 || c == 1),
            _ => {}
        }
        let m = match v {
            V::Empty | V::EmptyRow => return true,
            V::Num(m) | V::Tensor(_, m) => m,
            _ => return false,
        };
        m.data.iter().all(|z| match self {
            Self::Range {
                lower,
                upper,
                open_left,
                open_right,
            } => {
                z.im == 0.
                    && (if open_left {
                        z.re > lower
                    } else {
                        z.re >= lower
                    })
                    && (if open_right {
                        z.re < upper
                    } else {
                        z.re <= upper
                    })
            }
            Self::Finite => z.is_finite(),
            Self::NonNan => !z.is_nan(),
            Self::Real => z.im == 0.,
            Self::Nonzero => z.re != 0. || z.im != 0.,
            Self::Integer => z.im == 0. && z.re.fract() == 0.,
            Self::Positive => z.im == 0. && z.re > 0.,
            Self::Negative => z.im == 0. && z.re < 0.,
            Self::Nonnegative => z.im == 0. && z.re >= 0.,
            Self::Nonpositive => z.im == 0. && z.re <= 0.,
            Self::Numeric => !m.logical,
            _ => unreachable!(),
        })
    }
}

#[derive(Clone)]
struct Property {
    attributes: Attributes,
    initial: V,
    dimensions: Option<[Option<usize>; 2]>,
    validators: Vec<(String, Validator)>,
    double: bool,
}

impl Property {
    fn validate(&self, value: &V, key: &str) -> Result<()> {
        let (r, c) = value.shape();
        if self.dimensions.is_some_and(|[rows, cols]| {
            rows.is_some_and(|x| r != x)
                || cols.is_some_and(|x| c != x)
                || matches!(value, V::Tensor(..))
        }) || self.double
            && !matches!(value,V::Num(m) if !m.logical)
            && !matches!(value, V::Empty)
        {
            return Err(format!("Valeur incompatible avec la déclaration de {key}"));
        }
        for (name, test) in &self.validators {
            if !test.accepts(value) {
                return Err(format!("Valeur de {key} refusée par {name}"));
            }
        }
        Ok(())
    }
}

#[derive(Clone)]
struct Method<'a> {
    function: Function<'a>,
    attributes: Attributes,
    external: bool,
}

#[derive(Clone, Default)]
pub(super) struct Class<'a> {
    parent: Option<String>,
    handle: bool,
    abstract_class: bool,
    sealed: bool,
    fields: BTreeMap<&'a str, Property>,
    methods: BTreeMap<&'a str, Method<'a>>,
    accessors: BTreeMap<(&'a str, bool), Function<'a>>,
}

impl<'a> Parser<'a> {
    pub(super) fn operator(&mut self, op: &str, args: Vec<V>) -> Result<V> {
        let name = match op {
            "+" => "plus",
            "-" => "minus",
            "*" => "mtimes",
            ".*" => "times",
            "/" => "mrdivide",
            "./" => "rdivide",
            "\\" => "mldivide",
            ".\\" => "ldivide",
            "^" => "mpower",
            ".^" => "power",
            "==" => "eq",
            "~=" => "ne",
            "<" => "lt",
            ">" => "gt",
            "<=" => "le",
            ">=" => "ge",
            "&" => "and",
            "|" => "or",
            key => key,
        };
        if matches!(name, "eq" | "ne")
            && args.len() == 2
            && args[0].reference()
            && args[1].reference()
        {
            return self.references.compare(&args[0], &args[1], name);
        }
        let mut classes = args.iter().filter(|v| v.object()).map(V::kind);
        let class = classes.next().unwrap();
        if classes.any(|other| other != class) {
            return Err("Opérandes de deux classes distinctes non pris en charge".into());
        }
        for object in &args {
            self.check_instance(object)?;
        }
        let f = self
            .lookup_method(class, name, false)?
            .ok_or_else(|| format!("Opérateur {name} non défini pour {class}"))?;
        Ok(self.execute_function(name, f, args, 1, None)?.remove(0))
    }

    fn attributes(&mut self, methods: bool) -> Result<Attributes> {
        let mut attrs = Attributes::default();
        if !self.take("(") {
            return Ok(attrs);
        }
        let mut seen = BTreeSet::new();
        loop {
            let key = self.ident()?;
            if !seen.insert(key) {
                return Err(format!("Attribut dupliqué · {key}"));
            }
            match key {
                "Access" | "GetAccess" | "SetAccess" if !methods || key == "Access" => {
                    self.expect("=")?;
                    let access = if matches!(self.peek(), "{" | "?") {
                        self.access_list()?
                    } else {
                        match self.ident()? {
                            "public" => Access::Public,
                            "private" => Access::Private,
                            "protected" => Access::Protected,
                            value => {
                                return Err(format!("Visibilité non prise en charge · {value}"))
                            }
                        }
                    };
                    if key != "SetAccess" {
                        attrs.read = access
                    }
                    if key != "GetAccess" {
                        attrs.write = access
                    }
                }
                "Abstract" => attrs.abstract_member = self.attribute_flag()?,
                "Hidden" => attrs.hidden = self.attribute_flag()?,
                "Sealed" if methods => attrs.sealed = self.attribute_flag()?,
                "Static" if methods => attrs.static_method = self.attribute_flag()?,
                "Dependent" if !methods => attrs.dependent = self.attribute_flag()?,
                "Constant" if !methods => attrs.constant = self.attribute_flag()?,
                _ => return Err(format!("Attribut de classe non pris en charge · {key}")),
            }
            if self.take(")") {
                break;
            }
            self.expect(",")?;
        }
        if attrs.abstract_member
            && (attrs.sealed
                || attrs.constant
                || attrs.read == Access::Private
                || attrs.write == Access::Private)
        {
            return Err(
                "Membre abstrait incompatible avec Sealed, Constant ou un accès privé".into(),
            );
        }
        if attrs.dependent && attrs.constant
            || seen.contains("Access") && (seen.contains("SetAccess") || seen.contains("GetAccess"))
        {
            return Err("Attributs de propriété incompatibles".into());
        }
        Ok(attrs)
    }

    fn access_list(&mut self) -> Result<Access> {
        let many = self.take("{");
        let mut allowed = Vec::new();
        loop {
            self.expect("?")?;
            let first = self.ident()?;
            let target = self.qualified(first)?;
            if allowed.len() >= 32 || allowed.contains(&target) {
                return Err("Liste d’accès de classe invalide ou trop grande".into());
            }
            allowed.push(target);
            if !many || self.take("}") {
                break;
            }
            if !self.take(",") && !self.t[self.at].space {
                return Err("Séparateur de classes attendu".into());
            }
        }
        allowed.sort();
        if let Some(i) = self.grants.iter().position(|g| g == &allowed) {
            return Ok(Access::Listed(i));
        }
        self.grants.push(allowed);
        Ok(Access::Listed(self.grants.len() - 1))
    }

    fn attribute_flag(&mut self) -> Result<bool> {
        if !self.take("=") {
            return Ok(true);
        }
        match self.next() {
            "true" => Ok(true),
            "false" => Ok(false),
            _ => Err("Attribut booléen littéral attendu".into()),
        }
    }

    fn initial_value(&mut self) -> Result<V> {
        if self.take("[") {
            self.expect("]")?;
            return Ok(V::Empty);
        }
        let neg = self.take("-");
        let v = self.next();
        match v {
            "true" | "false" if !neg => Ok(V::boolean(v == "true")),
            _ if !neg && v.starts_with(['\'', '"']) && v.len() >= 2 => Ok(V::quoted(v)),
            _ => Ok(V::scalar(
                v.parse::<f64>()
                    .map_err(|_| "Valeur initiale littérale attendue")?
                    * if neg { -1. } else { 1. },
            )),
        }
    }

    // Class registration never evaluates a bound or looks up a workspace variable.
    fn validator_bound(&mut self) -> Result<f64> {
        let negative = self.take("-");
        if !negative {
            self.take("+");
        }
        let bound = self
            .next()
            .parse::<f64>()
            .ok()
            .filter(|x| !x.is_nan())
            .ok_or("Borne numérique littérale attendue")?;
        Ok(if negative { -bound } else { bound })
    }

    fn property_validator(&mut self, key: &str, name: &str) -> Result<Validator> {
        if !self.take("(") {
            return Validator::parse(name);
        }
        if self.ident()? != key {
            return Err(format!("Premier argument du validateur attendu · {key}"));
        }
        self.expect(",")?;
        let limit = self.validator_bound()?;
        let (lower, upper, open_left, open_right) = match name {
            "mustBeGreaterThan" => (limit, f64::INFINITY, true, false),
            "mustBeGreaterThanOrEqual" => (limit, f64::INFINITY, false, false),
            "mustBeLessThan" => (f64::NEG_INFINITY, limit, false, true),
            "mustBeLessThanOrEqual" => (f64::NEG_INFINITY, limit, false, false),
            "mustBeInRange" => {
                self.expect(",")?;
                let upper = self.validator_bound()?;
                let (mut left, mut right) = (false, false);
                while self.take(",") {
                    let flag = self.next();
                    match flag {
                        "'exclude-lower'" | "\"exclude-lower\"" if !left => left = true,
                        "'exclude-upper'" | "\"exclude-upper\"" if !right => right = true,
                        _ => return Err(format!("Option de borne incorrecte · {flag}")),
                    }
                }
                (limit, upper, left, right)
            }
            _ => return Err(format!("Validateur paramétré non pris en charge · {name}")),
        };
        self.expect(")")?;
        Ok(Validator::Range {
            lower,
            upper,
            open_left,
            open_right,
        })
    }

    pub(super) fn read_class(&mut self, expected: &'a str) -> Result<()> {
        let mut class = Class::default();
        if self.take("(") {
            let mut seen = BTreeSet::new();
            loop {
                let key = self.ident()?;
                if !seen.insert(key) {
                    return Err(format!("Attribut de classe dupliqué · {key}"));
                }
                match key {
                    "Sealed" => class.sealed = self.attribute_flag()?,
                    "Abstract" => class.abstract_class = self.attribute_flag()?,
                    _ => return Err(format!("Attribut de classe non pris en charge · {key}")),
                }
                if self.take(")") {
                    break;
                }
                self.expect(",")?;
            }
        }
        let name = self.ident()?;
        if expected.rsplit('.').next() != Some(name) || self.functions.contains_key(expected) {
            return Err("Nom de classe différent du fichier ou déjà utilisé".into());
        }
        if self.take("<") {
            let first = self.ident()?;
            let parent = self.qualified(first)?;
            if self.peek() == "&" {
                return Err("Seul l’héritage simple est disponible".into());
            }
            if parent == "handle" {
                class.handle = true
            } else {
                class.parent = Some(parent)
            }
        }
        self.separators();
        while !self.take("end") {
            let section = self.next();
            if !matches!(section, "properties" | "methods") {
                return Err(format!(
                    "Bloc de classe non pris en charge ou end manquant · {section}"
                ));
            }
            let attrs = self.attributes(section == "methods")?;
            self.separators();
            while !self.take("end") {
                class.abstract_class |= attrs.abstract_member;
                if section == "properties" {
                    let key = self.ident()?;
                    let dimensions = if self.take("(") {
                        let mut shape = [None; 2];
                        for (i, d) in shape.iter_mut().enumerate() {
                            if i == 1 {
                                self.expect(",")?
                            }
                            if !self.take(":") {
                                *d = Some(
                                    self.next()
                                        .parse::<usize>()
                                        .ok()
                                        .filter(|n| *n > 0 && *n <= MAX)
                                        .ok_or("Dimension de propriété incorrecte")?,
                                );
                            }
                        }
                        self.expect(")")?;
                        Some(shape)
                    } else {
                        None
                    };
                    let double = self.take("double");
                    let mut validators = vec![];
                    if self.take("{") {
                        loop {
                            let name = self.ident()?;
                            validators.push((name.to_owned(), self.property_validator(key, name)?));
                            if self.take("}") {
                                break;
                            }
                            self.expect(",")?;
                        }
                    }
                    let initial = if self.take("=") {
                        if attrs.dependent || attrs.abstract_member {
                            return Err(format!("Valeur initiale interdite · {key}"));
                        }
                        self.initial_value()?
                    } else if attrs.constant {
                        return Err(format!("Valeur de constante manquante · {key}"));
                    } else if dimensions == Some([Some(1), Some(1)]) && double {
                        V::scalar(0.)
                    } else {
                        V::Empty
                    };
                    let field = Property {
                        attributes: attrs,
                        initial,
                        dimensions,
                        validators,
                        double,
                    };
                    if !attrs.dependent && !attrs.abstract_member {
                        field.validate(&field.initial, key)?
                    }
                    if !matches!(self.peek(), "\n" | ";" | ",")
                        || class.fields.len() >= 256
                        || class.fields.insert(key, field).is_some()
                    {
                        return Err(format!(
                            "Propriété invalide, dupliquée ou limite de 256 atteinte · {key}"
                        ));
                    }
                } else {
                    if class.methods.len() + class.accessors.len() >= 256 {
                        return Err("Limite de 256 méthodes par classe".into());
                    }
                    let external = !self.take("function");
                    if attrs.abstract_member && !external {
                        return Err(
                            "Une méthode abstraite doit déclarer sa signature sans corps".into(),
                        );
                    }
                    let (key, f) = self.function_header(false, Some(expected), external)?;
                    if let Some((field, set)) = f.accessor {
                        if external
                            || attrs.static_method
                            || attrs.read != Access::Public
                            || f.inputs.len() != 1 + usize::from(set)
                            || (!set && f.outputs.len() != 1)
                            || f.outputs.len() > 1
                            || class.accessors.insert((field, set), f).is_some()
                        {
                            return Err(format!("Accesseur invalide ou dupliqué · {key}.{field}"));
                        }
                    } else if key == name
                        && (external || attrs.static_method || f.outputs.len() != 1)
                        || key != name && !attrs.static_method && f.inputs.is_empty()
                        || class
                            .methods
                            .insert(
                                key,
                                Method {
                                    function: f,
                                    attributes: attrs,
                                    external,
                                },
                            )
                            .is_some()
                    {
                        return Err(format!(
                            "Signature de méthode invalide ou dupliquée · {key}"
                        ));
                    }
                }
                self.separators();
            }
            self.separators();
        }
        self.separators();
        if class.abstract_class && class.sealed {
            return Err("Une classe abstraite ne peut pas être Sealed".into());
        }
        if self.peek() != ""
            || class.methods.keys().any(|k| class.fields.contains_key(k))
            || class.accessors.keys().any(|(key, _)| {
                class
                    .fields
                    .get(key)
                    .is_none_or(|f| f.attributes.constant || f.attributes.abstract_member)
            })
        {
            return Err("Fin de classe ou nom de membre invalide".into());
        }
        self.classes.insert(expected, class);
        Ok(())
    }

    pub(super) fn class_alias(&self, name: &str) -> Result<Option<String>> {
        if let Some(owner) = self.owner {
            return Ok((owner.rsplit('.').next() == Some(name)).then(|| owner.to_string()));
        }
        if self.calls != 0 {
            return Ok(None);
        }
        let mut matches = self
            .imports
            .iter()
            .filter(|s| s.rsplit('.').next() == Some(name));
        let first = matches.next();
        if matches.next().is_some() {
            return Err(format!("Import ambigu · {name}"));
        }
        Ok(first.cloned())
    }

    pub(super) fn lineage(&mut self, class: &str) -> Result<Vec<&'a str>> {
        let mut chain = Vec::new();
        let mut next = class;
        loop {
            let Some((&name, def)) = self.classes.get_key_value(next) else {
                self.missing = Some(next.into());
                return Err(format!("Classe introuvable · {next}"));
            };
            if chain.contains(&name) || chain.len() >= 8 {
                return Err(format!(
                    "Héritage cyclique ou profondeur supérieure à huit · {name}"
                ));
            }
            if def.sealed && !chain.is_empty() {
                return Err(format!(
                    "Héritage interdit depuis une classe Sealed · {name}"
                ));
            }
            chain.push(name);
            let Some(parent) = def.parent.as_deref() else {
                return Ok(chain);
            };
            next = parent;
        }
    }

    fn authorize(&mut self, owner: &str, key: &str, access: Access) -> Result<()> {
        if access == Access::Public || self.owner == Some(owner) {
            return Ok(());
        }
        if let Some(caller) = self.owner {
            if let Access::Listed(i) = access {
                let lineage = self.lineage(caller)?;
                if self.grants[i]
                    .iter()
                    .any(|name| lineage.contains(&name.as_str()))
                {
                    return Ok(());
                }
            } else if access == Access::Protected && self.lineage(caller)?.contains(&owner) {
                return Ok(());
            }
        }
        Err(format!("Accès interdit · {owner}.{key}"))
    }

    fn validate_overrides(&self, chain: &[&str]) -> Result<()> {
        if self.classes[chain[0]].abstract_class {
            return Err(format!("Classe abstraite non instanciable · {}", chain[0]));
        }
        let mut seen = BTreeMap::new();
        let mut properties = BTreeMap::new();
        for (i, &owner) in chain.iter().enumerate() {
            for (&key, field) in &self.classes[owner].fields {
                let attr = field.attributes;
                let access = (attr.read, attr.write);
                if attr.abstract_member {
                    match properties.get(key) {
                        Some(implementation) if *implementation == access => {}
                        Some(_) => {
                            return Err(format!(
                                "Accès incompatible avec la propriété abstraite · {owner}.{key}"
                            ))
                        }
                        None => {
                            return Err(format!(
                                "Propriété abstraite non implémentée · {owner}.{key}"
                            ))
                        }
                    }
                } else {
                    properties.insert(key, access);
                }
            }
            for (&key, method) in &self.classes[owner].methods {
                if owner.rsplit('.').next() == Some(key) {
                    continue;
                }
                let attr = method.attributes;
                if attr.abstract_member && !seen.contains_key(key) {
                    return Err(format!("Méthode abstraite non implémentée · {owner}.{key}"));
                }
                if let Some(&(j, access, static_method)) = seen.get(key) {
                    let child = chain[j];
                    if attr.sealed {
                        return Err(format!(
                            "Redéfinition interdite de la méthode Sealed · {owner}.{key}"
                        ));
                    }
                    if let Access::Listed(grant) = attr.read {
                        if !self.grants[grant]
                            .iter()
                            .any(|name| chain[j..].contains(&name.as_str()))
                        {
                            return Err(format!(
                                "Méthode parent inaccessible depuis {child} · {key}"
                            ));
                        }
                    }
                    if attr.read != Access::Private
                        && (attr.read != access || attr.static_method != static_method)
                    {
                        return Err(format!("Redéfinition incompatible de {key} dans {child} · Access ou Static différent"));
                    }
                }
                seen.insert(key, (i, attr.read, attr.static_method));
            }
        }
        Ok(())
    }

    pub(super) fn construct(&mut self, name: &str, args: Vec<V>, nout: usize) -> Result<Vec<V>> {
        if nout != 1 {
            return Err("Un constructeur renvoie un objet".into());
        }
        let chain = self.lineage(name)?;
        self.validate_overrides(&chain)?;
        let mut fields = Workspace::new();
        let mut controlled = chain.len() > 1;
        for &owner in &chain {
            let def = &self.classes[owner];
            controlled |= !def.accessors.is_empty();
            for (&key, p) in &def.fields {
                let a = p.attributes;
                if a.abstract_member {
                    continue;
                }
                controlled |= a.hidden
                    || a.read != Access::Public
                    || a.write != Access::Public
                    || a.constant
                    || a.dependent
                    || p.dimensions.is_some()
                    || !p.validators.is_empty()
                    || p.double;
                if fields.insert(key.into(), p.initial.clone()).is_some() {
                    return Err(format!("Propriété héritée redéfinie · {key}"));
                }
            }
        }
        let handle = chain.iter().any(|owner| self.classes[owner].handle);
        for &owner in &chain {
            let def = &self.classes[owner];
            if handle
                && ["delete", "eq", "ne", "isvalid"]
                    .iter()
                    .any(|key| def.methods.contains_key(key))
            {
                return Err(
                    "Les surcharges de delete, isvalid, eq et ne sur handle sont indisponibles"
                        .into(),
                );
            }
            if def
                .accessors
                .iter()
                .any(|((_, setter), f)| *setter && f.outputs.len() != usize::from(!handle))
            {
                return Err("Un mutateur de classe valeur renvoie l’objet, celui d’un handle ne renvoie rien".into());
            }
        }
        let obj = if handle {
            self.references.create(name, fields)?
        } else {
            V::Object(name.into(), fields, controlled)
        };
        Ok(vec![self.initialize(chain[0], args, obj)?])
    }

    fn initialize(&mut self, class: &'a str, args: Vec<V>, obj: V) -> Result<V> {
        let key = class.rsplit('.').next().unwrap();
        let Some(method) = self.classes[class].methods.get(key).cloned() else {
            if let Some(parent) = self.direct_parent(class)? {
                let owner = self.owner.replace(class);
                let result = self.initialize(parent, args, obj);
                self.owner = owner;
                return result;
            }
            return if args.is_empty() {
                Ok(obj)
            } else {
                Err("Constructeur par défaut sans argument".into())
            };
        };
        self.authorize(class, key, method.attributes.read)?;
        let name = obj.kind().to_owned();
        let identity = if let V::Reference(_, id) = &obj {
            Some(*id)
        } else {
            None
        };
        let updated = self
            .execute_function(class, method.function, args, 1, Some(obj))?
            .remove(0);
        if matches!(&updated,V::Object(actual,..) if actual==&name && identity.is_none())
            || matches!(&updated,V::Reference(actual,id) if actual==&name && identity==Some(*id) && self.references.fields(actual,*id).is_ok())
        {
            Ok(updated)
        } else {
            Err("Objet constructeur invalide".into())
        }
    }

    fn direct_parent(&mut self, owner: &str) -> Result<Option<&'a str>> {
        Ok(self.lineage(owner)?.get(1).copied())
    }

    // Run pre-initialization statements without exposing the partially built
    // object. The first use of the constructor output must be the parent call.
    pub(super) fn initialize_parent(&mut self, f: &Function<'a>, obj: V) -> Result<V> {
        let owner = f.owner.ok_or("Classe du constructeur absente")?;
        let Some(parent) = self.direct_parent(owner)? else {
            return Ok(obj);
        };
        let output = f.outputs[0];
        let mut found = None;
        let mut nested = 0;
        let mut brackets = 0;
        for i in f.start..f.stop {
            match self.t[i].s {
                "(" | "[" | "{" => brackets += 1,
                ")" | "]" | "}" => brackets -= 1,
                "if" | "for" | "while" if brackets == 0 => nested += 1,
                "end" if brackets == 0 => nested -= 1,
                name if name == output && self.t[i + 1].s == "@" => {
                    let begin = if i >= f.start + 2
                        && self.t[i - 2].s == output
                        && self.t[i - 1].s == "="
                    {
                        i - 2
                    } else {
                        i
                    };
                    if found.is_some()
                        || nested != 0
                        || brackets != 0
                        || begin == f.start
                        || !matches!(self.t[begin - 1].s, ";" | "," | "\n")
                        || self.t[f.start..begin].iter().any(|t| t.s == output)
                    {
                        return Err(
                            "Appel du constructeur parent tardif, conditionnel ou répété".into(),
                        );
                    }
                    found = Some((begin, i));
                }
                _ => {}
            }
        }
        let mut args = Vec::new();
        if let Some((begin, i)) = found {
            self.block(0, begin)?;
            if self.returning {
                return Err("Retour avant le constructeur parent".into());
            }
            self.at = i + 2;
            let first = self.ident()?;
            if self.qualified(first)? != parent {
                return Err(format!(
                    "Le constructeur doit appeler le parent direct · {parent}"
                ));
            }
            self.expect("(")?;
            args = self.args()?;
            if !matches!(self.peek(), "\n" | ";" | ",") {
                return Err("Fin d’appel du constructeur parent attendue".into());
            }
        }
        self.initialize(parent, args, obj)
    }

    pub(super) fn super_method(&mut self, key: &str, requested: Option<usize>) -> Result<Vec<V>> {
        let owner = self.owner.ok_or("Appel parent hors d’une méthode")?;
        if self.method != Some(key) {
            return Err("Une méthode ne peut appeler que son homonyme parent".into());
        }
        self.expect("@")?;
        let first = self.ident()?;
        let class = self.qualified(first)?;
        if self.direct_parent(owner)? != Some(class.as_str()) {
            return Err("Appel limité à la classe mère directe".into());
        }
        self.expect("(")?;
        let args = self.args()?;
        let object = args
            .first()
            .filter(|v| v.object())
            .ok_or("Objet de la classe dérivée attendu")?;
        if !self.lineage(object.kind())?.contains(&owner) {
            return Err("Objet étranger à la classe dérivée".into());
        }
        self.check_instance(object)?;
        let method = self
            .lookup_method(&class, key, false)?
            .ok_or("Méthode parente inconnue")?;
        let nout = requested.unwrap_or_else(|| usize::from(!method.outputs.is_empty()));
        self.execute_function(key, method, args, nout, None)
    }

    pub(super) fn lookup_method(
        &mut self,
        class: &str,
        key: &str,
        static_call: bool,
    ) -> Result<Option<Function<'a>>> {
        // A private method belongs to its defining class even if a subclass
        // declares an unrelated public method with the same name.
        let mut chain = self.lineage(class)?;
        // A public template method may call a protected step declared by
        // its own class and implemented by a more specific receiver. Grant
        // access to that step only, not to new members of the subclass.
        let mut protected_step = false;
        if let Some(caller) = self.owner {
            if let Some(i) = chain.iter().position(|name| *name == caller) {
                protected_step = chain[i..]
                    .iter()
                    .find_map(|owner| self.classes[owner].methods.get(key))
                    .is_some_and(|m| m.attributes.read == Access::Protected);
                if i > 0
                    && self.classes[caller]
                        .methods
                        .get(key)
                        .is_some_and(|m| m.attributes.read == Access::Private)
                {
                    chain.swap(0, i)
                }
            }
        }
        for owner in chain {
            if owner.rsplit('.').next() == Some(key) {
                return Ok(None);
            }
            let Some(method) = self.classes[owner].methods.get(key).cloned() else {
                continue;
            };
            if !protected_step || method.attributes.read != Access::Protected {
                self.authorize(owner, key, method.attributes.read)?;
            }
            if method.attributes.abstract_member {
                return Err(format!(
                    "Appel direct à une méthode abstraite · {owner}.{key}"
                ));
            }
            if method.attributes.static_method != static_call {
                return Err(format!(
                    "Appel statique ou d’instance incorrect · {owner}.{key}"
                ));
            }
            if !method.external {
                return Ok(Some(method.function));
            }
            let path = format!("{owner}.{key}");
            let Some(mut f) = self.functions.get(path.as_str()).cloned() else {
                self.missing = Some(path.clone());
                return Err(format!("Implémentation externe absente · {path}"));
            };
            if f.inputs.len() != method.function.inputs.len()
                || f.outputs.len() != method.function.outputs.len()
            {
                return Err(format!(
                    "Prototype incompatible avec le fichier externe · {path}"
                ));
            }
            f.owner = Some(owner);
            return Ok(Some(f));
        }
        Ok(None)
    }

    pub(super) fn call_member(
        &mut self,
        object: V,
        key: &str,
        requested: Option<usize>,
    ) -> Result<Vec<V>> {
        if object.reference() && matches!(key, "isvalid" | "delete") {
            if self.take("(") {
                self.expect(")")?
            }
            if key == "delete" && requested.is_none() {
                self.references.delete(&object)?;
                return Ok(Vec::new());
            }
            if key == "isvalid" && requested.unwrap_or(1) == 1 {
                return Ok(vec![self.references.isvalid(&object)?]);
            }
            return Err(format!("Nombre de sorties incorrect pour {key}"));
        }
        self.check_instance(&object)?;
        let class = object.kind();
        let f = self
            .lookup_method(class, key, false)?
            .ok_or_else(|| format!("Méthode inconnue · {class}.{key}"))?;
        let mut args = vec![object];
        if self.take("(") {
            args.extend(self.args()?)
        }
        let nout = requested.unwrap_or_else(|| usize::from(!f.outputs.is_empty()));
        self.execute_function(key, f, args, nout, None)
    }

    pub(super) fn public_methods(&mut self, class: &str) -> Result<V> {
        let mut names = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for owner in self.lineage(class)? {
            for (&key, m) in &self.classes[owner].methods {
                if owner != class && owner.rsplit('.').next() == Some(key) {
                    continue;
                }
                if seen.insert(key) && m.attributes.read == Access::Public && !m.attributes.hidden {
                    names.insert(key);
                }
            }
        }
        if names.is_empty() {
            return Ok(V::Empty);
        }
        Ok(V::Cells(
            names.len(),
            1,
            names.into_iter().map(|n| V::Text(n.into())).collect(),
        ))
    }

    pub(super) fn public_properties(&mut self, class: &str) -> Result<V> {
        let mut names = BTreeSet::new();
        for owner in self.lineage(class)? {
            for (&key, p) in &self.classes[owner].fields {
                if p.attributes.read == Access::Public && !p.attributes.hidden {
                    names.insert(key);
                }
            }
        }
        if names.is_empty() {
            return Ok(V::Empty);
        }
        Ok(V::Cells(
            names.len(),
            1,
            names.into_iter().map(|n| V::Text(n.into())).collect(),
        ))
    }

    fn property(&mut self, class: &str, key: &str, write: bool) -> Result<(&'a str, Attributes)> {
        for owner in self.lineage(class)? {
            if let Some(p) = self.classes[owner].fields.get(key) {
                let attrs = p.attributes;
                self.authorize(owner, key, if write { attrs.write } else { attrs.read })?;
                if write && attrs.constant {
                    return Err(format!("Constante en lecture seule · {owner}.{key}"));
                }
                return Ok((owner, attrs));
            }
        }
        Err(format!("{class} · propriété inconnue {key}"))
    }

    pub(super) fn constant(&mut self, name: &str) -> Result<V> {
        let (prefix, key) = name.rsplit_once('.').unwrap();
        let class = self.class_alias(prefix)?.unwrap_or_else(|| prefix.into());
        let (owner, attrs) = self.property(&class, key, false)?;
        if !attrs.constant {
            return Err(format!("Une instance de {class} est requise pour {key}"));
        }
        Ok(self.classes[owner].fields[key].initial.clone())
    }

    pub(super) fn check_instance(&self, object: &V) -> Result<()> {
        if object.reference() {
            for item in object.objects() {
                if let V::Reference(class, id) = item {
                    self.references.fields(class, *id)?;
                }
            }
        }
        Ok(())
    }

    pub(super) fn has_property(&self, object: &V, key: &str) -> Result<bool> {
        Ok(match &object.objects()[0] {
            V::Object(_, fields, _) => fields.contains_key(key),
            V::Reference(class, id) => self.references.fields(class, *id)?.contains_key(key),
            _ => false,
        })
    }

    pub(super) fn read_property(&mut self, object: V, key: &str) -> Result<V> {
        let class = object.kind();
        self.check_instance(&object)?;
        if !matches!(object, V::Object(_, _, false)) || self.classes.contains_key(class) {
            let (owner, attrs) = self.property(class, key, false)?;
            if self.owner != Some(owner) || self.accessor != Some((key, false)) {
                if let Some(f) = self.classes[owner].accessors.get(&(key, false)).cloned() {
                    let value = self
                        .execute_function(key, f, vec![object], 1, None)?
                        .remove(0);
                    self.classes[owner].fields[key].validate(&value, key)?;
                    return Ok(value);
                }
            }
            if attrs.dependent {
                return Err(format!("Accesseur de lecture manquant ou récursif · {key}"));
            }
        }
        let fields = match &object {
            V::Reference(class, id) => self.references.fields(class, *id)?,
            V::Object(_, fields, _) => fields,
            _ => return Err("Accès à une propriété scalaire attendu".into()),
        };
        fields
            .get(key)
            .cloned()
            .ok_or_else(|| format!("Propriété inconnue · {key}"))
    }

    pub(super) fn write_property(&mut self, slot: &mut V, key: &str, depth: usize) -> Result<()> {
        if let V::Object(class, fields, false) = slot {
            if !self.classes.contains_key(class.as_str()) {
                let field = fields
                    .get_mut(key)
                    .ok_or_else(|| format!("Propriété inconnue · {key}"))?;
                return self.set(field, depth);
            }
        }
        self.check_instance(slot)?;
        let class = slot.kind().to_owned();
        let (owner, attrs) = self.property(&class, key, true)?;
        let mut value = if self.peek() == "=" {
            V::Empty
        } else {
            self.read_property(slot.clone(), key)?
        };
        self.set(&mut value, depth)?;
        self.store_property(slot, key, value, owner, attrs)
    }

    pub(super) fn set_list_property(&mut self, slot: &mut V, key: &str, value: V) -> Result<()> {
        self.check_instance(slot)?;
        let (owner, attrs) = self.property(slot.kind(), key, true)?;
        self.store_property(slot, key, value, owner, attrs)
    }

    fn store_property(
        &mut self,
        slot: &mut V,
        key: &str,
        value: V,
        owner: &'a str,
        attrs: Attributes,
    ) -> Result<()> {
        let class = slot.kind().to_owned();
        self.classes[owner].fields[key].validate(&value, key)?;
        if self.owner != Some(owner) || self.accessor != Some((key, true)) {
            if let Some(f) = self.classes[owner].accessors.get(&(key, true)).cloned() {
                if slot.reference() {
                    self.execute_function(key, f, vec![slot.clone(), value], 0, None)?;
                    return Ok(());
                }
                let updated = self
                    .execute_function(key, f, vec![slot.clone(), value], 1, None)?
                    .remove(0);
                if !matches!(&updated,V::Object(actual,..) if actual==&class) {
                    return Err(format!("Le mutateur doit renvoyer un objet {class}"));
                }
                *slot = updated;
                return Ok(());
            }
        }
        if attrs.dependent {
            return Err(format!("Mutateur manquant ou récursif · {key}"));
        }
        match slot {
            V::Reference(class, id) => self.references.write(class, *id, key, value),
            V::Object(_, fields, _) => {
                fields.insert(key.into(), value);
                Ok(())
            }
            _ => Err("Sélectionnez un seul objet pour écrire sa propriété".into()),
        }
    }
}
