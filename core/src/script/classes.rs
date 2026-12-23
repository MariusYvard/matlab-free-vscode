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
}

#[derive(Clone, Copy, Default)]
struct Attributes {
    read: Access,
    write: Access,
    constant: bool,
    dependent: bool,
    static_method: bool,
}

#[derive(Clone)]
struct Property {
    attributes: Attributes,
    initial: V,
    scalar: bool,
    double: bool,
}

impl Property {
    fn validate(&self, value: &V, key: &str) -> Result<()> {
        if self.scalar && value.shape() != (1, 1)
            || self.double && !matches!(value,V::Num(m) if !m.logical) && !matches!(value, V::Empty)
        {
            return Err(format!("Valeur incompatible avec la déclaration de {key}"));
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
                    let access = match self.ident()? {
                        "public" => Access::Public,
                        "private" => Access::Private,
                        "protected" => Access::Protected,
                        value => return Err(format!("Visibilité non prise en charge · {value}")),
                    };
                    if key != "SetAccess" {
                        attrs.read = access
                    }
                    if key != "GetAccess" {
                        attrs.write = access
                    }
                }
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
        if attrs.dependent && attrs.constant
            || seen.contains("Access") && (seen.contains("SetAccess") || seen.contains("GetAccess"))
        {
            return Err("Attributs de propriété incompatibles".into());
        }
        Ok(attrs)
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

    pub(super) fn read_class(&mut self, expected: &'a str) -> Result<()> {
        let name = self.ident()?;
        if expected.rsplit('.').next() != Some(name) || self.functions.contains_key(expected) {
            return Err("Nom de classe différent du fichier ou déjà utilisé".into());
        }
        let mut class = Class::default();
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
                if section == "properties" {
                    let key = self.ident()?;
                    let scalar = self.take("(");
                    if scalar {
                        self.expect("1")?;
                        self.expect(",")?;
                        self.expect("1")?;
                        self.expect(")")?;
                    }
                    let double = self.take("double");
                    let initial = if self.take("=") {
                        if attrs.dependent {
                            return Err(format!("Valeur initiale interdite · {key}"));
                        }
                        self.initial_value()?
                    } else if attrs.constant {
                        return Err(format!("Valeur de constante manquante · {key}"));
                    } else if scalar && double {
                        V::scalar(0.)
                    } else {
                        V::Empty
                    };
                    let field = Property {
                        attributes: attrs,
                        initial,
                        scalar,
                        double,
                    };
                    if !attrs.dependent {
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
        if self.peek() != ""
            || class.methods.keys().any(|k| class.fields.contains_key(k))
            || class
                .accessors
                .keys()
                .any(|(key, _)| class.fields.get(key).is_none_or(|f| f.attributes.constant))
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
        if let (Access::Protected, Some(caller)) = (access, self.owner) {
            if self.lineage(caller)?.contains(&owner) {
                return Ok(());
            }
        }
        Err(format!("Accès interdit · {owner}.{key}"))
    }

    pub(super) fn construct(&mut self, name: &str, args: Vec<V>, nout: usize) -> Result<Vec<V>> {
        if nout != 1 {
            return Err("Un constructeur renvoie un objet".into());
        }
        let chain = self.lineage(name)?;
        let mut fields = Workspace::new();
        let mut controlled = chain.len() > 1;
        for &owner in &chain {
            let def = &self.classes[owner];
            controlled |= !def.accessors.is_empty();
            for (&key, p) in &def.fields {
                let a = p.attributes;
                controlled |= a.read != Access::Public
                    || a.write != Access::Public
                    || a.constant
                    || a.dependent
                    || p.scalar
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
        let mut obj = if handle {
            self.references.create(name, fields)?
        } else {
            V::Object(name.into(), fields, controlled)
        };
        let identity = if let V::Reference(_, id) = &obj {
            Some(*id)
        } else {
            None
        };
        let mut supplied = Some(args);
        for owner in chain.into_iter().rev() {
            let key = owner.rsplit('.').next().unwrap();
            let args = if owner == name {
                supplied.take().unwrap()
            } else {
                vec![]
            };
            if let Some(method) = self.classes[owner].methods.get(key).cloned() {
                if owner != name && !method.function.inputs.is_empty() {
                    return Err(format!(
                        "Constructeur parent avec arguments non pris en charge · {owner}"
                    ));
                }
                self.authorize(owner, key, method.attributes.read)?;
                obj = self
                    .execute_function(owner, method.function, args, 1, Some(obj))?
                    .remove(0);
                if !matches!(&obj,V::Object(actual,..) if actual==name && !handle)
                    && !matches!(&obj,V::Reference(actual,id) if actual==name && identity==Some(*id) && self.references.fields(actual,*id).is_ok())
                {
                    return Err("Objet constructeur invalide".into());
                }
            } else if !args.is_empty() {
                return Err("Constructeur par défaut sans argument".into());
            }
        }
        Ok(vec![obj])
    }

    pub(super) fn lookup_method(
        &mut self,
        class: &str,
        key: &str,
        static_call: bool,
    ) -> Result<Option<Function<'a>>> {
        for owner in self.lineage(class)? {
            if owner.rsplit('.').next() == Some(key) {
                return Ok(None);
            }
            let Some(method) = self.classes[owner].methods.get(key).cloned() else {
                continue;
            };
            self.authorize(owner, key, method.attributes.read)?;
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
                if seen.insert(key) && m.attributes.read == Access::Public {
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
                if p.attributes.read == Access::Public {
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
