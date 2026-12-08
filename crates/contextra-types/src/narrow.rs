//! Verengende Zahlkonvertierung, bei der „nicht darstellbar“ fachlich „nicht vorhanden“ heißt (`D-93`).

/// Konvertiert `value` verlustfrei nach `U`; `None`, wenn der Wert im Zieltyp nicht darstellbar ist.
///
/// Gedacht für Indizes und Zähler (`u64 → usize`, `usize → u32`), deren Überlauf nur
/// „kein gültiger Index“ bedeuten kann. Wo ein Überlauf ein Fehler ist, `try_from` mit
/// `map_err` verwenden.
#[inline]
pub fn try_narrow<T, U: TryFrom<T>>(value: T) -> Option<U> {
    #[expect(
        clippy::disallowed_methods,
        reason = "D-93/none-is-meaning: TryFromIntError trägt nur „passt nicht“, None drückt das vollständig aus"
    )]
    U::try_from(value).ok()
}

#[cfg(test)]
mod tests {
    use super::try_narrow;

    #[test]
    fn narrows_in_range_and_rejects_overflow() {
        assert_eq!(try_narrow::<u64, u32>(7), Some(7u32));
        assert_eq!(try_narrow::<u64, u32>(u64::from(u32::MAX) + 1), None);
        assert_eq!(try_narrow::<i64, usize>(-1), None);
    }
}
