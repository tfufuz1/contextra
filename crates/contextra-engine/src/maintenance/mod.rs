//! Hintergrundwartung (Gruppe 05, restored from 6d35858ff, restore/quarantine/05-maintenance-decay).
//!
//! Feature `decay-controller` (Default aus). Reine Berechnung ohne I/O, ohne Uhr und ohne
//! Zustand: Der Aufrufer liefert Signale und `TxId`-Differenzen. Löschen oder Ausblenden
//! entscheidet weiterhin allein der `ErasureLayer`-Pfad; dieses Modul liefert nur eine Bewertung.

pub mod decay;
