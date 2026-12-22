//! Öffentliche Funktionen eines Crates auf dem Syntaxbaum zählen (`B-952`).
//!
//! Von der Crate-Wurzel aus wird der Modulbaum aufgelöst (`x.rs`, `x/mod.rs`, inline,
//! `#[path]`). Gezählt wird, was von außen erreichbar ist: freie `pub fn` in öffentlichen
//! Modulen oder per `pub use` sichtbar (auch umbenannt und per Glob) sowie inhärente
//! `pub fn` aller Typen, die ein Aufrufer benennen oder über eine öffentliche Signatur
//! bzw. ein öffentliches Feld erhalten kann. Methoden in Traits tragen kein `pub` und
//! zählen nicht.
//!
//! `cfg` wird mit `test = falsch` ausgewertet: Was nur in Tests gilt, fällt weg; was
//! ein Feature verlangt (auch `any(test, feature = …)`), ist Opt-in-API.
//!
//! Was sich nicht sicher auflösen lässt, ist ein Fehler und wird nie übersprungen.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use syn::visit::Visit;
use syn::{Attribute, ImplItem, Item, Type, UseTree, Visibility};

/// Liefert den Inhalt einer Quelldatei; `None`, wenn es sie nicht gibt.
pub type Reader<'a> = dyn Fn(&Path) -> Option<String> + 'a;

/// Ergebnis der Zählung. Die Namen sind kanonisch (Definitionsort, nicht Exportpfad),
/// jede Funktion steht in genau einer Menge.
#[derive(Default)]
pub struct Report {
    /// Ohne Feature erreichbar.
    pub standard: BTreeSet<String>,
    /// Nur mit Feature erreichbar.
    pub opt_in: BTreeSet<String>,
    /// Erreichbar, aber `#[doc(hidden)]`.
    pub hidden: BTreeSet<String>,
    /// Re-Exporte fremder Crates. Ihre Funktionen kennt dieser Lauf nicht.
    pub external: BTreeSet<String>,
}

/// Sichtbarkeitsklasse eines Pfads; die kleinste über alle Pfade gewinnt.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Class {
    hidden: bool,
    opt_in: bool,
}

impl Class {
    fn and(self, other: Self) -> Self {
        Self {
            hidden: self.hidden || other.hidden,
            opt_in: self.opt_in || other.opt_in,
        }
    }
}

// --- Attribute --------------------------------------------------------------------------

/// `(kann wahr sein, kann falsch sein)` eines `cfg`-Prädikats bei `test = falsch`.
/// Unbekannte Schalter (Zielplattform, `contextra_loom`) sind frei.
fn eval_cfg(meta: syn::meta::ParseNestedMeta<'_>, features: bool) -> syn::Result<(bool, bool)> {
    let is = |name: &str| meta.path.is_ident(name);
    if is("all") || is("any") || is("not") {
        let mut parts = Vec::new();
        meta.parse_nested_meta(|inner| {
            parts.push(eval_cfg(inner, features)?);
            Ok(())
        })?;
        return Ok(if is("all") {
            (parts.iter().all(|p| p.0), parts.iter().any(|p| p.1))
        } else if is("any") {
            (parts.iter().any(|p| p.0), parts.iter().all(|p| p.1))
        } else {
            match parts.as_slice() {
                [(t, f)] => (*f, *t),
                _ => return Err(meta.error("not() erwartet genau ein Prädikat")),
            }
        });
    }
    if is("test") {
        return Ok((false, true));
    }
    let feature = is("feature");
    if meta.input.peek(syn::Token![=]) {
        meta.value()?.parse::<syn::LitStr>()?;
    }
    Ok((!feature || features, true))
}

/// Klasse eines Elements; `None`, wenn es außerhalb von Tests nie übersetzt wird.
fn classify(attrs: &[Attribute], at: &str) -> Result<Option<Class>, String> {
    let mut class = Class::default();
    for attr in attrs {
        let fail = |e: syn::Error| format!("{at}: Attribut nicht auswertbar: {e}");
        if attr.path().is_ident("cfg") {
            let holds = |features: bool| -> Result<bool, String> {
                let mut holds = true;
                attr.parse_nested_meta(|meta| {
                    holds &= eval_cfg(meta, features)?.0;
                    Ok(())
                })
                .map_err(fail)?;
                Ok(holds)
            };
            if !holds(false)? {
                if !holds(true)? {
                    return Ok(None);
                }
                class.opt_in = true;
            }
        } else if attr.path().is_ident("doc") {
            if let syn::Meta::List(list) = &attr.meta {
                class.hidden |= idents(&list.tokens.to_string()).any(|i| i == "hidden");
            }
        } else if attr.path().is_ident("cfg_attr") {
            if let syn::Meta::List(list) = &attr.meta {
                let text = list.tokens.to_string();
                if idents(&text).any(|i| i == "path" || i == "cfg" || i == "hidden") {
                    return Err(format!("{at}: cfg_attr mit path/cfg/hidden: {text}"));
                }
            }
        } else {
            check_attribute_known(attr, at)?;
        }
    }
    Ok(Some(class))
}

/// Ein unbekanntes Attribut kann ein Makro sein, das Funktionen erzeugt.
fn check_attribute_known(attr: &Attribute, at: &str) -> Result<(), String> {
    const KNOWN: &[&str] = &[
        "allow",
        "cold",
        "default",
        "deny",
        "deprecated",
        "derive",
        "error",
        "expect",
        "forbid",
        "from",
        "ignore",
        "inline",
        "instrument",
        "macro_export",
        "must_use",
        "non_exhaustive",
        "path",
        "repr",
        "serde",
        "source",
        "target_feature",
        "test",
        "track_caller",
        "warn",
    ];
    let path = attr.path();
    let first = path.segments.first().map(|s| s.ident.to_string());
    let last = path.segments.last().map(|s| s.ident.to_string());
    let tool = matches!(first.as_deref(), Some("clippy" | "rustfmt"));
    if tool || last.as_deref().is_some_and(|l| KNOWN.contains(&l)) {
        return Ok(());
    }
    Err(format!(
        "{at}: unbekanntes Attribut `{}`",
        last.unwrap_or_default()
    ))
}

fn idents(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|s| !s.is_empty())
}

fn is_public(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

// --- Modulbaum --------------------------------------------------------------------------

struct Module {
    name: String,
    parent: Option<usize>,
    decls: Vec<Decl>,
    imports: Vec<Import>,
}

struct Decl {
    name: String,
    public: bool,
    class: Class,
    kind: Kind,
}

enum Kind {
    Fn(Vec<Vec<String>>),
    Mod(usize),
    /// Struct, Enum, Union: mit den Typpfaden ihrer öffentlichen Felder.
    Type(Vec<Vec<String>>),
    /// Alias: Typpfade der rechten Seite.
    Alias(Vec<Vec<String>>),
    /// Trait: mit den Rückgabetypen seiner Methoden.
    Trait(Vec<Vec<String>>),
    Other,
}

struct Import {
    /// `None` bei Glob.
    name: Option<String>,
    path: Vec<String>,
    public: bool,
    class: Class,
}

struct Impl {
    module: usize,
    class: Class,
    self_path: Vec<String>,
    /// Generische Argumente, damit `impl S<A>` und `impl S<B>` getrennt zählen.
    self_key: String,
    methods: Vec<(String, Class, Vec<Vec<String>>)>,
}

#[derive(Default)]
struct Crate {
    modules: Vec<Module>,
    impls: Vec<Impl>,
    /// Lokale `macro_rules!`: Name -> Rumpf enthält `pub`.
    macros: BTreeMap<String, bool>,
    /// Aufrufe in Item-Position: (Makroname, Argumente enthalten `pub`, Ort).
    calls: Vec<(String, bool, String)>,
}

/// Verzeichnisse, gegen die `mod` in der aktuellen Datei auflöst.
#[derive(Clone)]
struct Dirs {
    /// Für `mod x;`.
    children: PathBuf,
    /// Für `#[path = "…"]`.
    path_attr: PathBuf,
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// Alle Typpfade, die in einem Typ vorkommen.
#[derive(Default)]
struct TypePaths(Vec<Vec<String>>);

impl<'ast> Visit<'ast> for TypePaths {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        self.0
            .push(path.segments.iter().map(|s| s.ident.to_string()).collect());
        syn::visit::visit_path(self, path);
    }
}

fn type_paths(ty: &Type) -> Vec<Vec<String>> {
    let mut v = TypePaths::default();
    v.visit_type(ty);
    v.0
}

fn return_paths(sig: &syn::Signature) -> Vec<Vec<String>> {
    match &sig.output {
        syn::ReturnType::Type(_, ty) => type_paths(ty),
        syn::ReturnType::Default => Vec::new(),
    }
}

fn field_paths<'a>(fields: impl Iterator<Item = &'a syn::Field>, all: bool) -> Vec<Vec<String>> {
    fields
        .filter(|f| all || is_public(&f.vis))
        .flat_map(|f| type_paths(&f.ty))
        .collect()
}

/// Findet inhärente `impl`-Blöcke in Funktionsrümpfen und Konstanten; sie wirken
/// crate-weit und entgingen sonst der Zählung.
#[derive(Default)]
struct NestedImpl(bool);

impl<'ast> Visit<'ast> for NestedImpl {
    fn visit_item_impl(&mut self, imp: &'ast syn::ItemImpl) {
        let public = imp.items.iter().any(|i| match i {
            ImplItem::Fn(f) => is_public(&f.vis),
            ImplItem::Macro(_) => true,
            _ => false,
        });
        self.0 |= imp.trait_.is_none() && public;
        syn::visit::visit_item_impl(self, imp);
    }
}

fn flatten_use(
    tree: &UseTree,
    prefix: &mut Vec<String>,
    public: bool,
    class: Class,
    out: &mut Vec<Import>,
) {
    let mut push = |name: Option<String>, path: Vec<String>| {
        out.push(Import {
            name,
            path,
            public,
            class,
        });
    };
    match tree {
        UseTree::Path(p) => {
            prefix.push(p.ident.to_string());
            flatten_use(&p.tree, prefix, public, class, out);
            prefix.pop();
        }
        UseTree::Group(g) => {
            for sub in &g.items {
                flatten_use(sub, prefix, public, class, out);
            }
        }
        UseTree::Name(n) => {
            let mut path = prefix.clone();
            if n.ident == "self" {
                push(path.last().cloned(), path);
            } else {
                path.push(n.ident.to_string());
                push(Some(n.ident.to_string()), path);
            }
        }
        UseTree::Rename(r) => {
            let mut path = prefix.clone();
            if r.ident != "self" {
                path.push(r.ident.to_string());
            }
            push(Some(r.rename.to_string()), path);
        }
        UseTree::Glob(_) => push(None, prefix.clone()),
    }
}

impl Crate {
    fn load_file(
        &mut self,
        read: &Reader<'_>,
        file: &Path,
        module: usize,
        mod_rs: bool,
    ) -> Result<(), String> {
        let at = file.display().to_string();
        let src = read(file).ok_or_else(|| format!("{at}: nicht lesbar"))?;
        let ast = syn::parse_file(&src).map_err(|e| format!("{at}: Parsefehler: {e}"))?;
        if classify(&ast.attrs, &at)?.is_none_or(|c| c != Class::default()) {
            return Err(format!(
                "{at}: datei-weites cfg/doc(hidden) nicht unterstützt"
            ));
        }
        let parent = file.parent().unwrap_or(Path::new("")).to_path_buf();
        let children = match file.file_stem() {
            Some(stem) if !mod_rs => parent.join(stem),
            _ => parent.clone(),
        };
        let dirs = Dirs {
            children,
            path_attr: parent,
        };
        self.load_items(read, &ast.items, module, &dirs, &at)
    }

    fn load_items(
        &mut self,
        read: &Reader<'_>,
        items: &[Item],
        module: usize,
        dirs: &Dirs,
        at: &str,
    ) -> Result<(), String> {
        for item in items {
            self.load_item(read, item, module, dirs, at)?;
        }
        Ok(())
    }

    fn declare(&mut self, module: usize, decl: Decl) {
        if let Some(m) = self.modules.get_mut(module) {
            m.decls.push(decl);
        }
    }

    fn load_item(
        &mut self,
        read: &Reader<'_>,
        item: &Item,
        module: usize,
        dirs: &Dirs,
        at: &str,
    ) -> Result<(), String> {
        let (attrs, vis, name, kind): (&[Attribute], &Visibility, String, Kind) = match item {
            Item::Mod(m) => return self.load_mod(read, m, module, dirs, at),
            Item::Impl(imp) => return self.load_impl(imp, module, at),
            Item::Use(u) => {
                let Some(class) = classify(&u.attrs, at)? else {
                    return Ok(());
                };
                let mut prefix = Vec::new();
                if u.leading_colon.is_some() {
                    prefix.push("::".to_string());
                }
                if let Some(m) = self.modules.get_mut(module) {
                    flatten_use(
                        &u.tree,
                        &mut prefix,
                        is_public(&u.vis),
                        class,
                        &mut m.imports,
                    );
                }
                return Ok(());
            }
            Item::Macro(m) => {
                if classify(&m.attrs, at)?.is_none() {
                    return Ok(());
                }
                let has_pub = idents(&m.mac.tokens.to_string()).any(|i| i == "pub");
                let name = m.mac.path.segments.last().map(|s| s.ident.to_string());
                if m.mac.path.is_ident("macro_rules") {
                    if let Some(ident) = &m.ident {
                        *self.macros.entry(ident.to_string()).or_default() |= has_pub;
                    }
                } else {
                    let name = name.unwrap_or_default();
                    self.calls.push((name, has_pub, at.to_string()));
                }
                return Ok(());
            }
            Item::Fn(f) => (
                &f.attrs,
                &f.vis,
                f.sig.ident.to_string(),
                Kind::Fn(return_paths(&f.sig)),
            ),
            Item::Struct(s) => (
                &s.attrs,
                &s.vis,
                s.ident.to_string(),
                Kind::Type(field_paths(s.fields.iter(), false)),
            ),
            Item::Enum(e) => (
                &e.attrs,
                &e.vis,
                e.ident.to_string(),
                Kind::Type(field_paths(
                    e.variants.iter().flat_map(|v| v.fields.iter()),
                    true,
                )),
            ),
            Item::Union(u) => (
                &u.attrs,
                &u.vis,
                u.ident.to_string(),
                Kind::Type(field_paths(u.fields.named.iter(), false)),
            ),
            Item::Type(t) => (
                &t.attrs,
                &t.vis,
                t.ident.to_string(),
                Kind::Alias(type_paths(&t.ty)),
            ),
            Item::Trait(t) => (
                &t.attrs,
                &t.vis,
                t.ident.to_string(),
                Kind::Trait(
                    t.items
                        .iter()
                        .filter_map(|i| match i {
                            syn::TraitItem::Fn(f) => Some(return_paths(&f.sig)),
                            _ => None,
                        })
                        .flatten()
                        .collect(),
                ),
            ),
            Item::Const(c) => (&c.attrs, &c.vis, c.ident.to_string(), Kind::Other),
            Item::Static(s) => (&s.attrs, &s.vis, s.ident.to_string(), Kind::Other),
            Item::ExternCrate(e) => (&e.attrs, &e.vis, e.ident.to_string(), Kind::Other),
            other => return Err(format!("{at}: nicht unterstütztes Item {}", kind_of(other))),
        };
        let Some(class) = classify(attrs, at)? else {
            return Ok(());
        };
        let mut nested = NestedImpl::default();
        nested.visit_item(item);
        if nested.0 {
            return Err(format!("{at}: inhärentes impl innerhalb von `{name}`"));
        }
        if matches!(item, Item::ExternCrate(_)) && is_public(vis) {
            return Err(format!("{at}: `pub extern crate {name}`"));
        }
        self.declare(
            module,
            Decl {
                name,
                public: is_public(vis),
                class,
                kind,
            },
        );
        Ok(())
    }

    fn load_mod(
        &mut self,
        read: &Reader<'_>,
        m: &syn::ItemMod,
        parent: usize,
        dirs: &Dirs,
        at: &str,
    ) -> Result<(), String> {
        let name = m.ident.to_string();
        let Some(class) = classify(&m.attrs, &format!("{at}: mod {name}"))? else {
            return Ok(());
        };
        let mut explicit = None;
        for attr in &m.attrs {
            if let syn::Meta::NameValue(nv) = &attr.meta {
                if nv.path.is_ident("path") {
                    let syn::Expr::Lit(syn::ExprLit {
                        lit: syn::Lit::Str(s),
                        ..
                    }) = &nv.value
                    else {
                        return Err(format!("{at}: #[path] von `{name}` ist keine Zeichenkette"));
                    };
                    explicit = Some(s.value());
                }
            }
        }
        let id = self.modules.len();
        self.modules.push(Module {
            name: name.clone(),
            parent: Some(parent),
            decls: Vec::new(),
            imports: Vec::new(),
        });
        self.declare(
            parent,
            Decl {
                name: name.clone(),
                public: is_public(&m.vis),
                class,
                kind: Kind::Mod(id),
            },
        );
        if let Some((_, items)) = &m.content {
            let inner = match &explicit {
                Some(p) => normalize(&dirs.path_attr.join(p)),
                None => dirs.children.join(&name),
            };
            let dirs = Dirs {
                children: inner.clone(),
                path_attr: inner,
            };
            return self.load_items(read, items, id, &dirs, at);
        }
        if let Some(p) = explicit {
            // Eine per `#[path]` geladene Datei löst ihre Kinder wie `mod.rs` auf.
            let file = normalize(&dirs.path_attr.join(p));
            return self.load_file(read, &file, id, true);
        }
        let flat = dirs.children.join(format!("{name}.rs"));
        let nested = dirs.children.join(&name).join("mod.rs");
        match (read(&flat).is_some(), read(&nested).is_some()) {
            (true, false) => self.load_file(read, &flat, id, false),
            (false, true) => self.load_file(read, &nested, id, true),
            (true, true) => Err(format!("{at}: mod {name} ist doppelt vorhanden")),
            (false, false) => Err(format!("{at}: Datei für mod {name} fehlt")),
        }
    }

    fn load_impl(&mut self, imp: &syn::ItemImpl, module: usize, at: &str) -> Result<(), String> {
        let Some(class) = classify(&imp.attrs, at)? else {
            return Ok(());
        };
        let mut nested = NestedImpl::default();
        for item in &imp.items {
            nested.visit_impl_item(item);
        }
        if nested.0 {
            return Err(format!("{at}: inhärentes impl innerhalb eines impl-Blocks"));
        }
        if imp.trait_.is_some() {
            return Ok(());
        }
        let mut methods = Vec::new();
        for item in &imp.items {
            match item {
                ImplItem::Fn(f) if is_public(&f.vis) => {
                    let name = f.sig.ident.to_string();
                    if let Some(c) = classify(&f.attrs, &format!("{at}: fn {name}"))? {
                        methods.push((name, c, return_paths(&f.sig)));
                    }
                }
                ImplItem::Macro(m) => {
                    let has_pub = idents(&m.mac.tokens.to_string()).any(|i| i == "pub");
                    let name = m.mac.path.segments.last().map(|s| s.ident.to_string());
                    self.calls
                        .push((name.unwrap_or_default(), has_pub, at.to_string()));
                }
                _ => {}
            }
        }
        if methods.is_empty() {
            return Ok(());
        }
        let Type::Path(self_ty) = imp.self_ty.as_ref() else {
            return Err(format!("{at}: inhärentes impl auf einem Nicht-Pfad-Typ"));
        };
        let self_path = self_ty
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect();
        let self_key = type_paths(&imp.self_ty)
            .iter()
            .skip(1)
            .map(|p| p.join("::"))
            .collect::<Vec<_>>()
            .join(",");
        self.impls.push(Impl {
            module,
            class,
            self_path,
            self_key,
            methods,
        });
        Ok(())
    }

    fn check_macros(&self) -> Result<(), String> {
        const HARMLESS: &[&str] = &["thread_local", "compile_error"];
        for (name, args_pub, at) in &self.calls {
            let generates_pub = match self.macros.get(name) {
                Some(body_pub) => *body_pub,
                None => !HARMLESS.contains(&name.as_str()),
            };
            if generates_pub || *args_pub {
                return Err(format!(
                    "{at}: Makro `{name}!` kann öffentliche Funktionen erzeugen"
                ));
            }
        }
        Ok(())
    }
}

fn kind_of(item: &Item) -> &'static str {
    match item {
        Item::ForeignMod(_) => "extern-Block",
        Item::TraitAlias(_) => "Trait-Alias",
        _ => "(unbekannte Syntax)",
    }
}

// --- Namensauflösung --------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Def {
    Module(usize),
    /// Deklaration `(Modul, Index)`.
    Item(usize, usize),
}

enum Target {
    Local(Def, Class),
    External(String),
}

struct Resolver<'a> {
    krate: &'a Crate,
    extern_crates: &'a BTreeSet<String>,
}

type Seen = BTreeSet<(usize, String)>;

impl Resolver<'_> {
    fn module(&self, id: usize) -> Result<&Module, String> {
        self.krate
            .modules
            .get(id)
            .ok_or_else(|| format!("internes Modul {id} fehlt"))
    }

    fn path_of(&self, id: usize) -> String {
        let mut parts = Vec::new();
        let mut current = self.krate.modules.get(id);
        while let Some(m) = current {
            parts.push(m.name.as_str());
            current = m.parent.and_then(|p| self.krate.modules.get(p));
        }
        parts.reverse();
        parts.join("::")
    }

    /// Alles, was `name` in Modul `id` bedeutet (alle Namensräume).
    fn lookup(&self, id: usize, name: &str, seen: &mut Seen) -> Result<Vec<Target>, String> {
        if !seen.insert((id, name.to_string())) {
            return Ok(Vec::new());
        }
        let module = self.module(id)?;
        let mut out = Vec::new();
        for (index, decl) in module.decls.iter().enumerate() {
            if decl.name == name {
                let def = match decl.kind {
                    Kind::Mod(m) => Def::Module(m),
                    _ => Def::Item(id, index),
                };
                out.push(Target::Local(def, decl.class));
            }
        }
        for import in &module.imports {
            if import.name.as_deref() == Some(name) {
                out.extend(with_class(
                    self.resolve(id, &import.path, seen)?,
                    import.class,
                ));
            }
        }
        if out.is_empty() {
            for import in module.imports.iter().filter(|i| i.name.is_none()) {
                for target in self.resolve(id, &import.path, &mut seen.clone())? {
                    if let Target::Local(Def::Module(m), class) = target {
                        let found = self.lookup(m, name, seen)?;
                        out.extend(with_class(found, class.and(import.class)));
                    }
                }
            }
        }
        Ok(out)
    }

    /// Löst einen Pfad aus Sicht von Modul `from` auf.
    fn resolve(
        &self,
        from: usize,
        path: &[String],
        seen: &mut Seen,
    ) -> Result<Vec<Target>, String> {
        let text = path.join("::");
        let unresolved = || format!("{}: `{text}` nicht auflösbar", self.path_of(from));
        let mut rest = path;
        let mut current = from;
        match rest.first().map(String::as_str) {
            Some("::") => return Ok(vec![Target::External(text)]),
            Some("crate") => {
                current = 0;
                rest = rest.get(1..).unwrap_or_default();
            }
            Some("self") => rest = rest.get(1..).unwrap_or_default(),
            Some("super") => {
                while rest.first().is_some_and(|s| s == "super") {
                    current = self.module(current)?.parent.ok_or_else(unresolved)?;
                    rest = rest.get(1..).unwrap_or_default();
                }
            }
            Some(first) => {
                // Ein `use x::y` darf nicht an seinem eigenen Namen hängen bleiben.
                if self.lookup(from, first, &mut seen.clone())?.is_empty()
                    || (path.len() == 1 && self.extern_crates.contains(first))
                {
                    if self.extern_crates.contains(first) {
                        return Ok(vec![Target::External(text)]);
                    }
                    return Err(unresolved());
                }
            }
            None => return Ok(Vec::new()),
        }
        let Some((last, prefix)) = rest.split_last() else {
            return Ok(vec![Target::Local(Def::Module(current), Class::default())]);
        };
        let mut class = Class::default();
        for (position, segment) in prefix.iter().enumerate() {
            let found = self.lookup(current, segment, &mut seen.clone())?;
            let mut next = None;
            for target in found {
                match target {
                    Target::Local(Def::Module(m), c) => next = Some((m, c)),
                    Target::External(e) => {
                        let tail = rest.get(position + 1..).unwrap_or_default().join("::");
                        return Ok(vec![Target::External(format!("{e}::{tail}"))]);
                    }
                    // `Enum::Variante`: erreichbar wird der Typ.
                    Target::Local(def, c) if position + 1 == prefix.len() => {
                        return Ok(vec![Target::Local(def, class.and(c))]);
                    }
                    Target::Local(..) => {}
                }
            }
            let (module, c) = next.ok_or_else(unresolved)?;
            current = module;
            class = class.and(c);
        }
        let found = self.lookup(current, last, seen)?;
        if found.is_empty() {
            return Err(unresolved());
        }
        Ok(with_class(found, class).collect())
    }
}

fn with_class(targets: Vec<Target>, class: Class) -> impl Iterator<Item = Target> {
    targets.into_iter().map(move |t| match t {
        Target::Local(def, c) => Target::Local(def, c.and(class)),
        external => external,
    })
}

// --- Erreichbarkeit ---------------------------------------------------------------------

struct Walk<'a> {
    resolver: Resolver<'a>,
    /// Beste Klasse je erreichbarer Definition.
    reached: BTreeMap<Def, Class>,
    queue: Vec<Def>,
    external: BTreeSet<String>,
    methods: BTreeMap<String, Class>,
}

impl Walk<'_> {
    fn reach(&mut self, def: Def, class: Class) {
        let better = self.reached.get(&def).is_none_or(|old| class < *old);
        if better {
            self.reached.insert(def, class);
            self.queue.push(def);
        }
    }

    fn take(&mut self, targets: Vec<Target>, class: Class) {
        for target in targets {
            match target {
                Target::Local(def, c) => self.reach(def, c.and(class)),
                Target::External(e) => {
                    self.external.insert(e);
                }
            }
        }
    }

    /// Typen aus Signaturen und Feldern. Nicht auflösbar heißt hier: Generik,
    /// Prelude oder fremdes Crate, also kein Typ dieses Crates.
    fn take_types(&mut self, module: usize, paths: &[Vec<String>], class: Class) {
        for path in paths {
            let Ok(targets) = self.resolver.resolve(module, path, &mut Seen::new()) else {
                continue;
            };
            for target in targets {
                if let Target::Local(def @ Def::Item(..), c) = target {
                    self.reach(def, c.and(class));
                }
            }
        }
    }

    fn visit_module(&mut self, id: usize, class: Class) -> Result<(), String> {
        let krate = self.resolver.krate;
        let module = krate.modules.get(id).ok_or("internes Modul fehlt")?;
        for (index, decl) in module.decls.iter().enumerate().filter(|(_, d)| d.public) {
            let def = match decl.kind {
                Kind::Mod(m) => Def::Module(m),
                _ => Def::Item(id, index),
            };
            self.reach(def, class.and(decl.class));
        }
        for import in &module.imports {
            if !import.public {
                continue;
            }
            let targets = self.resolver.resolve(id, &import.path, &mut Seen::new())?;
            let class = class.and(import.class);
            if import.name.is_some() {
                self.take(targets, class);
                continue;
            }
            for target in targets {
                match target {
                    Target::Local(Def::Module(m), c) => self.visit_module(m, class.and(c))?,
                    // Glob über Enum-Varianten.
                    Target::Local(def, c) => self.reach(def, class.and(c)),
                    Target::External(e) => {
                        self.external.insert(format!("{e}::*"));
                    }
                }
            }
        }
        Ok(())
    }

    fn visit(&mut self, def: Def, impls: &BTreeMap<Def, Vec<&Impl>>) -> Result<(), String> {
        let class = self.reached.get(&def).copied().unwrap_or_default();
        let (module, index) = match def {
            Def::Module(id) => return self.visit_module(id, class),
            Def::Item(module, index) => (module, index),
        };
        let krate = self.resolver.krate;
        let decl = krate
            .modules
            .get(module)
            .and_then(|m| m.decls.get(index))
            .ok_or("interne Deklaration fehlt")?;
        match &decl.kind {
            Kind::Fn(paths) | Kind::Type(paths) | Kind::Trait(paths) | Kind::Alias(paths) => {
                self.take_types(module, paths, class);
            }
            Kind::Mod(_) | Kind::Other => {}
        }
        for imp in impls.get(&def).into_iter().flatten() {
            for (name, method_class, paths) in &imp.methods {
                let class = class.and(imp.class).and(*method_class);
                let generics = if imp.self_key.is_empty() {
                    String::new()
                } else {
                    format!("<{}>", imp.self_key)
                };
                let key = format!(
                    "{}::{}{generics}::{name}",
                    self.resolver.path_of(module),
                    decl.name
                );
                let best = self.methods.entry(key).or_insert(class);
                *best = (*best).min(class);
                self.take_types(imp.module, paths, class);
            }
        }
        Ok(())
    }
}

/// Zählt die erreichbaren öffentlichen Funktionen des Crates mit Wurzel `lib`.
///
/// `extern_crates` sind die Namen, die als fremde Crates gelten (Abhängigkeiten sowie
/// `std`, `core`, `alloc`).
pub fn analyze(
    read: &Reader<'_>,
    lib: &Path,
    extern_crates: &BTreeSet<String>,
) -> Result<Report, String> {
    let mut krate = Crate::default();
    krate.modules.push(Module {
        name: "crate".to_string(),
        parent: None,
        decls: Vec::new(),
        imports: Vec::new(),
    });
    krate.load_file(read, lib, 0, true)?;
    krate.check_macros()?;

    let resolver = Resolver {
        krate: &krate,
        extern_crates,
    };
    let mut impls: BTreeMap<Def, Vec<&Impl>> = BTreeMap::new();
    for imp in &krate.impls {
        let mut targets = resolver.resolve(imp.module, &imp.self_path, &mut Seen::new())?;
        // Aliasketten bis zum Typ verfolgen.
        let mut found = None;
        for _ in 0..16 {
            let Some(Target::Local(def @ Def::Item(m, i), _)) = targets.first() else {
                break;
            };
            match krate.modules.get(*m).and_then(|x| x.decls.get(*i)) {
                Some(Decl {
                    kind: Kind::Alias(paths),
                    ..
                }) => {
                    let Some(first) = paths.first() else { break };
                    targets = resolver.resolve(*m, first, &mut Seen::new())?;
                }
                Some(Decl {
                    kind: Kind::Type(_) | Kind::Trait(_),
                    ..
                }) => {
                    found = Some(*def);
                    break;
                }
                _ => break,
            }
        }
        let def = found.ok_or_else(|| {
            format!(
                "{}: Typ `{}` eines impl-Blocks nicht auflösbar",
                resolver.path_of(imp.module),
                imp.self_path.join("::")
            )
        })?;
        impls.entry(def).or_default().push(imp);
    }

    let mut walk = Walk {
        resolver,
        reached: BTreeMap::new(),
        queue: Vec::new(),
        external: BTreeSet::new(),
        methods: BTreeMap::new(),
    };
    walk.reach(Def::Module(0), Class::default());
    while let Some(def) = walk.queue.pop() {
        walk.visit(def, &impls)?;
    }

    let mut all = walk.methods.clone();
    for (def, class) in &walk.reached {
        if let Def::Item(module, index) = *def {
            let decl = krate.modules.get(module).and_then(|m| m.decls.get(index));
            if let Some(decl) = decl.filter(|d| matches!(d.kind, Kind::Fn(_))) {
                let key = format!("{}::{}", walk.resolver.path_of(module), decl.name);
                let best = all.entry(key).or_insert(*class);
                *best = (*best).min(*class);
            }
        }
    }
    let mut report = Report {
        external: walk.external,
        ..Report::default()
    };
    for (name, class) in all {
        let set = if class.hidden {
            &mut report.hidden
        } else if class.opt_in {
            &mut report.opt_in
        } else {
            &mut report.standard
        };
        set.insert(name);
    }
    Ok(report)
}
