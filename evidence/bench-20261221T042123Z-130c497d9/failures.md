# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)

## `build__bench__competitive_kv` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```
error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
```

## `build__bench__engine_core_bench` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```
error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
```

## `build__vector__acorn_vs_post_filter` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```
error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
```

## `build__vector__distance_bench` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
```

## `build__vector__distance_nan_impact_bench` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
```

## `build__vector__hnsw_bench` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
```

## `build__vector__hnsw_insert_bench` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
```

## `build__vector__sq8_bench` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
```

## `fmt` - FAIL

rc=1

```
(B[m[32m+        );
(B[m         assert_eq!(
             allowed.1, 0,
             "gelöschter Datensatz darf nicht im MandatorySync-MetadataIndex auftauchen"
Diff in <REPO>/crates/contextra-mcp/src/tests.rs:1298:
         TOOL_REGISTRY.len(),
         "Doppelte Werkzeugnamen in TOOL_REGISTRY"
     );
[31m-    assert_eq!(
(B[m[31m-        actual, expected,
(B[m[31m-        "TOOL_REGISTRY weicht von SPEC §9.3 ab"
(B[m[31m-    );
(B[m[32m+    assert_eq!(actual, expected, "TOOL_REGISTRY weicht von SPEC §9.3 ab");
(B[m     assert!(
         !actual.contains_key("contextra_forget"),
         "contextra_forget darf nicht registriert sein"
Diff in <REPO>/crates/contextra-mcp/src/tests.rs:1337:
     // 2. Mit allow_erase wird jedes nicht-`true` confirm abgelehnt (INV-MCP-2).
     let (base, _tmp2) = create_mock_server_with_write(true).await;
     let server_erase = Arc::new(
[31m-        McpServer::with_sandbox(
(B[m[31m-            base.db.clone(),
(B[m[31m-            base.embedder.clone(),
(B[m[31m-            base.sandbox.clone(),
(B[m[31m-        )
(B[m[31m-        .with_erase_enabled(true),
(B[m[32m+        McpServer::with_sandbox(base.db.clone(), base.embedder.clone(), base.sandbox.clone())
(B[m[32m+            .with_erase_enabled(true),
(B[m     );
[31m-    for confirm_val in [None, Some(json!(false)), Some(json!("true")), Some(json!(1)), Some(Value::Null)] {
(B[m[32m+    for confirm_val in [
(B[m[32m+        None,
(B[m[32m+        Some(json!(false)),
(B[m[32m+        Some(json!("true")),
(B[m[32m+        Some(json!(1)),
(B[m[32m+        Some(Value::Null),
(B[m[32m+    ] {
(B[m         let mut params = json!({
             "scope": "document",
             "collection": "default",
Diff in <REPO>/crates/contextra-mcp/src/tests.rs:1352:
             "reason": "user_request"
         });
         if let Some(v) = confirm_val {
[31m-            params.as_object_mut().expect("object").insert("confirm".to_string(), v);
(B[m[32m+            params
(B[m[32m+                .as_object_mut()
(B[m[32m+                .expect("object")
(B[m[32m+                .insert("confirm".to_string(), v);
(B[m         }
[31m-        let resp = server_erase.handle(make_request("contextra_erase", params)).await;
(B[m[32m+        let resp = server_erase
(B[m[32m+            .handle(make_request("contextra_erase", params))
(B[m[32m+            .await;
(B[m         let err = resp
             .error
             .expect("contextra_erase ohne confirm: true muss abgelehnt werden");
Diff in <REPO>/crates/contextra-types/src/contracts.rs:94:
 /// Fusionsmodus der hybriden Suche (`WS-8`, `D-208`, `D-211`).
 ///
 /// In Release 1.0 liefert `ConvexCombination` in der Engine den Fehler „nicht unterstützt“.
[31m-#[derive(
(B[m[31m-    Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize,
(B[m[31m-)]
(B[m[32m+#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
(B[m #[non_exhaustive]
 pub enum FusionMode {
     /// Gewichtete Reciprocal Rank Fusion (`RRF_K = 60`).
Diff in <REPO>/crates/contextra-types/src/contracts.rs:179:
             20 => Ok(Self::CTX_ERR_NOT_FOUND),
             21 => Ok(Self::CTX_ERR_CONFLICT),
             22 => Ok(Self::CTX_ERR_BUSY),
[31m-            _ => Err(ContextraError::InvalidInput("invalid ffi status code".into())),
(B[m[32m+            _ => Err(ContextraError::InvalidInput(
(B[m[32m+                "invalid ffi status code".into(),
(B[m[32m+            )),
(B[m         }
     }
 }
Diff in <REPO>/crates/contextra-types/src/contracts.rs:234:
     type Error = ContextraError;
 
     fn try_from(raw: u64) -> Result<Self, Self::Error> {
[31m-        Self::try_new(raw).ok_or_else(|| ContextraError::InvalidInput("subject id must not be 0".into()))
(B[m[32m+        Self::try_new(raw)
(B[m[32m+            .ok_or_else(|| ContextraError::InvalidInput("subject id must not be 0".into()))
(B[m     }
 }
 
Diff in <REPO>/crates/contextra-types/src/contracts.rs:272:
     type Error = ContextraError;
 
     fn try_from(raw: u64) -> Result<Self, Self::Error> {
[31m-        Self::try_new(raw).ok_or_else(|| ContextraError::InvalidInput("register id must not be 0".into()))
(B[m[32m+        Self::try_new(raw)
(B[m[32m+            .ok_or_else(|| ContextraError::InvalidInput("register id must not be 0".into()))
(B[m     }
 }
 
Diff in <REPO>/crates/contextra-types/src/profile.rs:71:
             2 => Ok(Self::EDGE),
             3 => Ok(Self::STANDARD),
             4 => Ok(Self::REGULATED),
[31m-            _ => Err(ContextraError::InvalidInput("unsupported profile id".into())),
(B[m[32m+            _ => Err(ContextraError::InvalidInput(
(B[m[32m+                "unsupported profile id".into(),
(B[m[32m+            )),
(B[m         }
     }
 }
Diff in <REPO>/crates/contextra-types/tests/ws8_anchors_suite.rs:83:
     assert_eq!(u64::from(s), 42);
     assert_eq!(SubjectId::try_from(42).expect("gültig"), s);
     let sj = serde_json::to_string(&s).expect("serialisierbar");
[31m-    assert_eq!(serde_json::from_str::<SubjectId>(&sj).expect("deserialisierbar"), s);
(B[m[32m+    assert_eq!(
(B[m[32m+        serde_json::from_str::<SubjectId>(&sj).expect("deserialisierbar"),
(B[m[32m+        s
(B[m[32m+    );
(B[m 
     assert!(RegisterId::try_new(0).is_none());
     assert!(RegisterId::try_from(0).is_err());
Diff in <REPO>/crates/contextra-types/tests/ws8_anchors_suite.rs:92:
     assert_eq!(u64::from(r), u64::MAX);
     assert_eq!(RegisterId::try_from(u64::MAX).expect("gültig"), r);
     let rj = serde_json::to_string(&r).expect("serialisierbar");
[31m-    assert_eq!(serde_json::from_str::<RegisterId>(&rj).expect("deserialisierbar"), r);
(B[m[32m+    assert_eq!(
(B[m[32m+        serde_json::from_str::<RegisterId>(&rj).expect("deserialisierbar"),
(B[m[32m+        r
(B[m[32m+    );
(B[m }
 
 #[test]
Diff in <REPO>/crates/contextra-vector/src/codec.rs:250:
     if version != CODEC_VERSION {
         return Err(VectorError::Format(FormatError::Corrupt {
             kind: CorruptKind::Version,
[31m-            detail: format!("nicht unterstützte Codec-Version {version} (erwartet {CODEC_VERSION})"),
(B[m[32m+            detail: format!(
(B[m[32m+                "nicht unterstützte Codec-Version {version} (erwartet {CODEC_VERSION})"
(B[m[32m+            ),
(B[m         }));
     }
     body.get(8..).ok_or_else(|| {
Diff in <REPO>/crates/contextra-vector/src/codec.rs:844:
             let mut layers = Vec::with_capacity(max_l.saturating_add(1));
             for layer in 0..=max_l {
                 let mut conns = Vec::new();
[31m-                self.inner.hot.arena.read_ram_node_connections_into(
(B[m[31m-                    node_idx,
(B[m[31m-                    layer,
(B[m[31m-                    cfg.m,
(B[m[31m-                    &mut conns,
(B[m[31m-                );
(B[m[32m+                self.inner
(B[m[32m+                    .hot
(B[m[32m+                    .arena
(B[m[32m+                    .read_ram_node_connections_into(node_idx, layer, cfg.m, &mut conns);
(B[m                 layers.push(conns);
             }
             node_layers.push(layers);
Diff in <REPO>/crates/contextra-vector/src/codec.rs:1060:
         // Trailer: 32 BLAKE3
         assert_eq!(encoded.len(), 17 + 24 + 32);
         assert_eq!(&encoded[..4], b"CTXF");
[31m-        assert_eq!(u32::from_le_bytes([encoded[4], encoded[5], encoded[6], encoded[7]]), 1);
(B[m[31m-        assert_eq!(u32::from_le_bytes([encoded[8], encoded[9], encoded[10], encoded[11]]), 4);
(B[m[32m+        assert_eq!(
(B[m[32m+            u32::from_le_bytes([encoded[4], encoded[5], encoded[6], encoded[7]]),
(B[m[32m+            1
(B[m[32m+        );
(B[m[32m+        assert_eq!(
(B[m[32m+            u32::from_le_bytes([encoded[8], encoded[9], encoded[10], encoded[11]]),
(B[m[32m+            4
(B[m[32m+        );
(B[m         assert_eq!(encoded[12], 0);
[31m-        assert_eq!(u32::from_le_bytes([encoded[13], encoded[14], encoded[15], encoded[16]]), 1);
(B[m[31m-        assert_eq!(u32::from_le_bytes([encoded[17], encoded[18], encoded[19], encoded[20]]), 7);
(B[m[32m+        assert_eq!(
(B[m[32m+            u32::from_le_bytes([encoded[13], encoded[14], encoded[15], encoded[16]]),
(B[m[32m+            1
(B[m[32m+        );
(B[m[32m+        assert_eq!(
(B[m[32m+            u32::from_le_bytes([encoded[17], encoded[18], encoded[19], encoded[20]]),
(B[m[32m+            7
(B[m[32m+        );
(B[m 
         // Golden-Hash als Regressionsanker für Cross-ISA-Bitstabilität.
         let golden_fp = flat.fingerprint();
Diff in <REPO>/crates/contextra-vector/src/flat.rs:511:
                 let Ok(slot_u32) = u32::try_from(slot_usize) else {
                     continue;
                 };
[31m-                let (Some(&params), Some(range)) = (page.params.get(off), span(off, self.dimension))
(B[m[32m+                let (Some(&params), Some(range)) =
(B[m[32m+                    (page.params.get(off), span(off, self.dimension))
(B[m                 else {
                     continue;
                 };
```

## `clippy` - FAIL

10/19 Crates gruen; rot: contextra(57), bench(57), cli(57), engine(57), mcp(57), ports(3), types(17), vector(58), storebench(57)

```

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `contextra_types::DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `contextra_types::DistanceMetric`
   = note: `contextra_types::DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
```

## `zero_panic_clippy` - FAIL

12 Crates gruen; rot: contextra(error[E0599]: no variant named `Corrupt` found for enum `error::FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`), bench(error[E0599]: no variant named `Corrupt` found for enum `error::FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`), cli(error[E0

```
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `error::FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `error::FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `error::CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `contextra_types::DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `contextra_types::DistanceMetric`
   = note: `contextra_types::DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
```

## `gate_docs_consistency` - FAIL

rc=1

```
$ bash -c python3 tools/checks/docs_consistency.py --self-test && python3 tools/checks/docs_consistency.py
# cwd=<REPO> wiederholungen=1 timeout=1800s speicherlimit=0.0GiB TMPDIR=<REPO>/evidence/bench-20261221T042123Z-130c497d9/tmp

Selbsttest grün: saubere Fixture ohne Befund, 18 Rot-Proben schlagen an.
[K10] Backlog: crates/contextra-ports/BACKLOG.md: B-150 hat unbekannte Evidenz `Statisch geprüft (Cargo durch `iso.sh`-RAM-Schranke blockiert)`
docs_consistency: 1 Befund(e)
```

## `stress__store__par_1` - FAIL

808 Tests (par#1), 6 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 4 Waermepause(n): Zeitgrenzen in Tests nicht wertbar

```
        PASS [   0.012s] (676/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_default_trait_removed
        PASS [   0.092s] (677/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_atomicity_under_contention
        PASS [   0.011s] (678/808) contextra-store::core toctou_put_if_absent::proof_trait_default_removed
        PASS [   0.249s] (679/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_sees_uncommitted_staged_write
        PASS [   0.254s] (680/808) contextra-store::core tombstone_scan::test_scan_prefix_all_deleted_returns_empty
        PASS [   0.103s] (681/808) contextra-store::core tombstone_scan::test_scan_prefix_excludes_tombstones
        PASS [   0.312s] (682/808) contextra-store::core tombstone_scan::test_scan_prefix_excludes_tombstones_after_flush
        PASS [   0.317s] (683/808) contextra-store::core v0_red_store::t_13_restart_equivalence_after_abrupt_drop
        PASS [   0.012s] (684/808) contextra-store::core v0_red_store::t_scan_1_blind_scanner_must_not_mint_valid_witness
        PASS [   0.014s] (685/808) contextra-store::core vfs_sstable_recovery_lifecycle::test_fault_vfs_rename_failure_cleans_up_tmp
        PASS [   0.612s] (686/808) contextra-store::core v0_red_store::restart_without_rebuild
        PASS [   0.015s] (687/808) contextra-store::core vfs_sstable_recovery_lifecycle::test_sstable_lifecycle_on_vfs
        PASS [   0.047s] (688/808) contextra-store::core vfs_write_private::ersetzen_haelt_0600_und_hinterlaesst_keine_temp_datei
        PASS [   0.050s] (689/808) contextra-store::core vfs_write_private::private_datei_hat_modus_0600_und_inhalt
        PASS [   0.107s] (690/808) contextra-store::core wal_crash_tail::b08_genulltes_neuestes_segment_jeder_laenge_oeffnet
        PASS [   0.043s] (691/808) contextra-store::core wal_crash_tail::b08_nicht_null_bytes_ohne_header_bleiben_fail_closed
        PASS [   1.455s] (692/808) contextra-store::core wal_crash_tail::b526_buffered_rotation_macht_das_abgeloeste_segment_dauerhaft
        PASS [   0.036s] (693/808) contextra-store::core wal_crash_tail::enospc_beim_anhang_im_vorgefuellten_bereich
        PASS [   0.046s] (694/808) contextra-store::core wal_crash_tail::enospc_beim_wachstum_des_segments
        PASS [   0.108s] (695/808) contextra-store::core wal_header_lost::zeroed_wal_header_with_frames_stays_fail_closed
        PASS [   0.388s] (696/808) contextra-store::core wal_mfw5_v0_red::v0_red_mfw5_ambiguous_tail_quarantines_instead_of_silent_drop
        PASS [   0.151s] (697/808) contextra-store::core wal_mfw5_v0_red::v0_red_mfw5_ambiguous_tail_under_fail_policy_errors
        PASS [   0.100s] (698/808) contextra-store::core wal_mfw5_v0_red::v0_red_mfw5_new_store_writes_mfw5_header
        PASS [   0.162s] (699/808) contextra-store::core wal_repair::repair_wal_kuerzt_abgerissenen_tail_nach_close_und_liefert_open_report
        PASS [   0.051s] (700/808) contextra-store::core wal_repair::repair_wal_lehnt_offene_instanz_mit_already_locked_ab
        PASS [   0.025s] (701/808) contextra-store::core wal_reserve::ohne_platz_fuer_reserve_oeffnet_der_store_read_only
        PASS [   0.053s] (702/808) contextra-store::core wal_reserve::reserve_entsteht_neu_und_writes_laufen_weiter
        PASS [   0.101s] (703/808) contextra-store::core wal_reserve::wal_enospc_mit_reserve_wird_read_only_statt_poisoned
        PASS [   0.028s] (704/808) contextra-store::core wal_sync_wahl::wal_sync_waehlt_nach_dateiwachstum
        PASS [   0.119s] (705/808) contextra-store::core wal_systematic_crash::crash_exactly_at_fsync_after_commit_marker
        PASS [  17.084s] (706/808) contextra-store::core sstable_block_bloom_fpr::test_block_bloom_fpr_under_2_percent_on_10k_negative_keys
        PASS [   3.049s] (707/808) contextra-store::core wal_systematic_crash::systematic_crash_at_every_wal_io_point
        PASS [  21.396s] (708/808) contextra-store::core st_befunde::s2_live_state_equals_replay_state
        PASS [  24.804s] (709/808) contextra-store::core sstable_audit::test_sstable_bitflip_all_byte_positions
        PASS [  17.624s] (710/808) contextra-store::core wal_crash_tail::b08_crashpunkte_verlieren_nie_bestaetigte_commits
        PASS [  22.623s] (711/808) contextra-store::core tenant_scoped_storage::scan_prefix_never_crosses_tenant_boundary
        PASS [  76.950s] (712/808) contextra-store::core model_based_mvcc_flush::prop_model_based_mvcc_flush_simulation
        PASS [  92.523s] (713/808) contextra-store::core sstable_audit::test_sstable_truncation_all_byte_positions
        PASS [   0.358s] (714/808) contextra-store::core wal_truncate_ordering::proof_concurrent_flush_and_truncate_no_panic
        PASS [   1.096s] (715/808) contextra-store::core wps_erase_segments::seg_lease_blocks_unlink_until_released
        PASS [   1.370s] (716/808) contextra-store::core wps_erase_segments::erase_document_purges_vector_and_text_segments
        PASS [   1.473s] (717/808) contextra-store::core wps_erase_segments::seg_crash_between_unlink_and_sync_dir_resumes
        PASS [   1.479s] (718/808) contextra-store::core wps_erase_segments::seg_crash_between_manifest_and_unlink_resumes
        PASS [   1.507s] (719/808) contextra-store::core wps_erase_segments::purge_flush_crash_after_manifest_before_sync_dir
        FAIL [   1.622s] (720/808) contextra-store::core wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes
  stdout ───

    running 1 test
    test wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes ... FAILED

    failures:

    failures:
        wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 420 filtered out; finished in 1.61s

  stderr ───

    thread 'wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes' panicked at crates/contextra-store/tests/core/wps_erase_segments.rs:578:50:
    called `Result::unwrap()` on an `Err` value: Busy { active: 2 }
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   1.659s] (721/808) contextra-store::core wps_erase_segments::seg_rewrite_bundles_jobs_with_started_purge
        PASS [   1.811s] (722/808) contextra-store::core wps_erase_segments::purge_flush_crash_after_segments_before_manifest
        PASS [   1.441s] (723/808) contextra-store::core wps_erase_segments::t_seg_5_restricted_job_keeps_view_after_crash
        PASS [   1.550s] (724/808) contextra-store::core wps_flush_delta::crash_flush_after_manifest_before_sync_dir
        PASS [   2.068s] (725/808) contextra-store::core wps_erase_segments::seg_rewrite_enospc_is_pending_never_sealed
        PASS [   1.923s] (726/808) contextra-store::core wps_flush_delta::crash_flush_after_segments_before_manifest
        PASS [   0.547s] (727/808) contextra-store::core wps_segment_lifecycle::t_gate_1_gated_slot_has_no_payload_in_segment
        PASS [   0.245s] (728/808) contextra-store::core wps_segment_lifecycle::t_inv_1_data_dir_inventory_cleans_orphan_derived_files
        PASS [   1.906s] (729/808) contextra-store::core wps_segment_lifecycle::t_apply_3_replay_over_budget_flushes_or_errors
        PASS [   0.097s] (730/808) contextra-store::core wps_segment_lifecycle::t_inv_1_open_reports_quarantine_files
        PASS [   0.362s] (731/808) contextra-store::core wps_segment_lifecycle::t_inv_1_open_removes_wal_segments_below_checkpoint
        PASS [   0.366s] (732/808) contextra-store::core wps_segment_lifecycle::t_seg_1_reopen_restores_views_from_segments
        PASS [   2.852s] (733/808) contextra-store::core wps_erase_segments::t_seg_4_restore_after_erase_equals_replay
        PASS [   1.324s] (734/808) contextra-store::core wps_segment_lifecycle::t_enc_1_encrypted_store_segments_contain_no_plaintext_terms
        PASS [   0.088s] (735/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_prefix_bound_overflow
        PASS [   0.563s] (736/808) contextra-store::core wps_segment_lifecycle::t_seg_2_no_double_apply_after_restore
        FAIL [   0.409s] (737/808) contextra-store::core wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error
  stdout ───

    running 1 test
    test wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error ... FAILED

    failures:

    failures:
        wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 420 filtered out; finished in 0.40s

  stderr ───

    thread 'wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error' panicked at crates/contextra-store/tests/core/wps_segment_lifecycle.rs:602:5:
    T-SEG-3: erwartet SegmentCorrupt, erhalten None
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.049s] (738/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_uncommitted_rollback_leakage
        PASS [   0.067s] (739/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_scan_ordering_inversion
        PASS [   0.428s] (740/808) contextra-store::core wps_wal_hot_path::t_wal_1_one_fsync_per_batch_one_open_per_segment
        PASS [   0.365s] (741/808) contextra-store::differential proptest_model_based::test_failing_proptest_sequence
        PASS [   4.204s] (742/808) contextra-store::core wps_flush_delta::t_flush_1_flush_cost_scales_with_delta
        PASS [   3.297s] (743/808) contextra-store::core wps_segment_lifecycle::t_gc_1_data_dir_bounded_after_n_flushes
        PASS [   0.021s] (744/808) contextra-store::fault b514_manifest_poison::b514_manifest_partial_write_poisons_manifest_and_health
        PASS [   0.017s] (745/808) contextra-store::fault b55c_hardening::b55c_recovery_cleanup_syncs_dir_and_counts_failure
        PASS [   0.013s] (746/808) contextra-store::fault b55c_hardening::b55c_sstable_finish_wraps_post_rename_sync_dir_as_replaced_sync_open
        PASS [   0.023s] (747/808) contextra-store::fault b55c_hardening::recovery_stale_wal_sync_dir_fehler_zaehlt_in_open_report
        PASS [   0.100s] (748/808) contextra-store::fault commit_core_batch_rollback::test_batch_rollback_does_not_truncate_valid_history
        PASS [   0.021s] (749/808) contextra-store::fault create_collection_atomic::create_collection_validates_binding_fields
        PASS [   1.171s] (750/808) contextra-store::differential redb_operation_sequence::ops_debug_output_is_bounded
        PASS [   2.985s] (751/808) contextra-store::fault create_collection_atomic::p6_ingest_create_collection_matrix_positive_control
        PASS [   0.106s] (752/808) contextra-store::fault disk_full_during_write::test_disk_full_during_embedding_write_leaves_no_phantom_state
        PASS [   0.051s] (753/808) contextra-store::fault durability_outcome_typed::failed_fsync_reports_unknown_then_poisoned_and_close_fails_closed
        PASS [   2.854s] (754/808) contextra-store::fault create_collection_atomic::p6_ingest_create_collection_prefix_matrix
        PASS [   0.068s] (755/808) contextra-store::fault durability_outcome_typed::second_open_is_a_typed_lock_error
        PASS [   0.489s] (756/808) contextra-store::fault gen_cutover::failed_cutover_frame_leaves_old_generation_and_removes_stage
        PASS [   0.627s] (757/808) contextra-store::fault gen_cutover::cutover_moves_referenced_records_and_survives_reopen
        PASS [   0.130s] (758/808) contextra-store::fault gen_cutover::stale_cutover_is_rejected
        PASS [   0.453s] (759/808) contextra-store::fault group_commit_actor::durable_group_reports_committed_when_next_fails
        PASS [   0.443s] (760/808) contextra-store::fault group_commit_actor::failed_group_append_outcomes_agree_with_restart
        PASS [   6.765s] (761/808) contextra-store::differential redb_operation_sequence::differential_redb_concurrent_compaction_under_load
        PASS [   0.012s] (762/808) contextra-store::fault replaced_sync_open::copy_durable_fehler_vor_rename_ist_nicht_ersetzt
        PASS [   0.331s] (763/808) contextra-store::fault group_commit_actor::parallel_commits_all_durable_after_reopen
        PASS [   0.012s] (764/808) contextra-store::fault replaced_sync_open::copy_durable_sync_dir_fehler_ist_ersetzt_sync_offen
        PASS [   0.071s] (765/808) contextra-store::fault st_befunde_fault::st06_poison_blocks_flush
        PASS [   0.466s] (766/808) contextra-store::fault t_out_1_flusher_drop::v0_red_t_out_1_flusher_drop_after_sync_reports_outcome_unknown
        PASS [   0.012s] (767/808) contextra-store::fault v3_actor_faults::d92_rejects_legacy_store_without_touching_directory
        PASS [   0.138s] (768/808) contextra-store::fault v3_actor_faults::f14_enospc_on_flush_enters_read_only_degraded_while_reads_and_erase_work
        PASS [   0.997s] (769/808) contextra-store::fault t_apply_1_replay_over_budget::v0_red_t_apply_1_replay_over_budget_must_not_silently_exceed_ram_limit
        PASS [   1.400s] (770/808) contextra-store::fault group_commit_actor::torn_write_tail_is_cut_and_never_acked
        PASS [   0.094s] (771/808) contextra-store::fault v3_actor_faults::t_apply_2_invariant_violation_fails_open_with_wal_apply_failed
        PASS [   0.573s] (772/808) contextra-store::fault v3_actor_faults::i12_wal_checkpoint_truncation_detected_fail_stop
        PASS [   0.017s] (773/808) contextra-store::loom_txn normal_tests::test_concurrent_snapshot_registry_stress
        PASS [   0.011s] (774/808) contextra-store::loom_txn normal_tests::test_pin_current_and_gc_horizon_contract
        PASS [   0.271s] (775/808) contextra-store::fault v3_actor_faults::v4_fused_flush_persists_time_index_for_restart_without_wal_replay
        PASS [   0.288s] (776/808) contextra-store::fault wal_write_failure_recovery::wal_write_failure_poisons_and_reopen_recovers
        PASS [   1.388s] (777/808) contextra-store::proc_fd_exhaustion test_recovery_fd_exhaustion_regression
        PASS [  13.850s] (778/808) contextra-store::core wps_flush_delta::t_flush_2_chain_merge_keeps_chain_le_8
        PASS [  15.975s] (779/808) contextra-store::differential redb_operation_sequence::differential_redb_under_memory_pressure_large_values
        PASS [  49.151s] (780/808) contextra-store::differential campaign_prop_lsm_ops::prop_campaign_lsm_differential_simulation
        PASS [  52.620s] (781/808) contextra-store::differential redb_operation_sequence::differential_lsm_vs_redb
        PASS [  75.859s] (782/808) contextra-store::differential proptest_model_based::prop_model_based_lsm_simulation
        FAIL [   8.873s] (783/808) contextra-store::proc_resource_leaks t_replay_rss_1_streaming_replay_bounded
  stdout ───

    running 1 test
    T-REPLAY-RSS-1: WAL 256 MiB, Frames 1024, RSS-Delta 91 MiB
    test t_replay_rss_1_streaming_replay_bounded ... FAILED

    failures:

    failures:
        t_replay_rss_1_streaming_replay_bounded

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 8.83s

  stderr ───

    thread 't_replay_rss_1_streaming_replay_bounded' panicked at crates/contextra-store/tests/proc_resource_leaks.rs:248:5:
    Replay-RSS-Delta 91 MiB ≥ 64 MiB bei 256 MiB WAL
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.050s] (784/808) contextra-store::stress campaign_stress_store::test_campaign_cancel_safety_intent_locks
        PASS [   0.510s] (785/808) contextra-store::scan_alloc seek_springt_und_liefert_reihenfolge
        PASS [   0.685s] (786/808) contextra-store::stress campaign_stress_store::test_campaign_group_commit_stress_200_tasks
        PASS [   1.026s] (787/808) contextra-store::scan_alloc scan_10k_ohne_allokation
        PASS [   3.511s] (788/808) contextra-store::stress campaign_stress_store::test_campaign_commit_rollback_flush_interleaving_32_tasks
        PASS [   3.202s] (789/808) contextra-store::stress chaos_memory_pressure::test_chaos_memory_pressure_sequential_and_concurrent
        PASS [   4.545s] (790/808) contextra-store::stress chaos_power_cut::test_chaos_power_cut_sigkill_recovery
        PASS [   1.015s] (791/808) contextra-store::stress chaos_task_massacre::test_chaos_task_massacre
        PASS [  12.912s] (792/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_bloomfilter_bitflip
        PASS [  12.577s] (793/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_index_bitflip
        PASS [  12.551s] (794/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_trailer_bitflip
        PASS [  14.535s] (795/808) contextra-store::scan_alloc borrowing_scan_differenztest_gegen_scan_range
        PASS [  14.093s] (796/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_datablock_bitflip
        PASS [  27.692s] (797/808) contextra-store::proc_resource_leaks test_file_descriptor_leak_on_repeated_open_close
        PASS [  39.015s] (798/808) contextra-store::proc_resource_leaks test_memory_rss_footprint_under_continuous_load
        PASS [  15.195s] (799/808) contextra-store::stress wal_recovery_runtime_stall::test_wal_recovery_linear_throughput_no_runtime_stall
        PASS [   0.014s] (800/808) contextra-store::sync_facade rwlock_liest_geschriebenen_wert
        PASS [   0.014s] (801/808) contextra-store::sync_facade try_lock_scheitert_bei_gehaltenem_guard
        PASS [   0.014s] (802/808) contextra-store::txn tx_buffer_kv::budget_rejection_leaves_no_key_tracking
        PASS [   0.014s] (803/808) contextra-store::txn tx_buffer_byte_budget::tx_buffer_byte_budget_freed_on_drain_discard_reap
        PASS [   0.014s] (804/808) contextra-store::txn tx_buffer_byte_budget::tx_buffer_byte_budget_exceeded
        PASS [   0.014s] (805/808) contextra-store::txn campaign_cov_tx_buffer_reap::test_tx_buffer_reap_orphans_bounded_exact_capping_and_time_injection
        PASS [   0.016s] (806/808) contextra-store::sync_facade mutex_serialisiert_zwei_schreiber
        PASS [   0.009s] (807/808) contextra-store::txn tx_buffer_kv::reap_removes_key_tracking
        PASS [   0.053s] (808/808) contextra-store::txn tx_buffer_kv::no_budget_or_key_drift
────────────
     Summary [ 441.603s] 808 tests run: 802 passed (2 slow), 6 failed, 14 skipped
        FAIL [   2.052s] (377/808) contextra-store::core crash_recovery::crash_open_10k_frames_unter_500ms
        FAIL [   1.085s] (445/808) contextra-store::core erasure_crash_phases::crash_after_purge_before_seal_resumes_erase
        FAIL [   0.113s] (569/808) contextra-store::core open_preflight_race::veraltete_vorpruefung_ueberspringt_keine_open_inventur
        FAIL [   1.622s] (720/808) contextra-store::core wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes
        FAIL [   0.409s] (737/808) contextra-store::core wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error
        FAIL [   8.873s] (783/808) contextra-store::proc_resource_leaks t_replay_rss_1_streaming_replay_bounded
error: test run failed
```

## `stress__store__t1_2` - FAIL

808 Tests (t1#2), 6 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.040s] (676/808) contextra-store::core tenant_scoped_storage::verschachtelte_huellen_praefigieren_zweifach
        PASS [   0.113s] (677/808) contextra-store::core test_wp02_flush_mvcc_bug::test_flush_loses_old_mvcc_versions_bug
        PASS [   0.041s] (678/808) contextra-store::core tmp_file_naming_determinism::test_temp_file_naming_pattern_and_determinism
        PASS [   0.014s] (679/808) contextra-store::core tmpfs_klasse::tmpfs_mit_optin_laesst_sich_oeffnen
        PASS [   0.011s] (680/808) contextra-store::core tmpfs_klasse::tmpfs_wird_ohne_optin_abgelehnt
        PASS [   0.029s] (681/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_atomicity
        PASS [   0.039s] (682/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_atomicity_under_contention
        PASS [   0.012s] (683/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_default_trait_removed
        PASS [   0.041s] (684/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_sees_uncommitted_staged_write
        PASS [   0.011s] (685/808) contextra-store::core toctou_put_if_absent::proof_trait_default_removed
        PASS [   0.042s] (686/808) contextra-store::core tombstone_scan::test_scan_prefix_all_deleted_returns_empty
        PASS [   0.042s] (687/808) contextra-store::core tombstone_scan::test_scan_prefix_excludes_tombstones
        PASS [   0.106s] (688/808) contextra-store::core tombstone_scan::test_scan_prefix_excludes_tombstones_after_flush
        PASS [   0.210s] (689/808) contextra-store::core v0_red_store::restart_without_rebuild
        PASS [   0.134s] (690/808) contextra-store::core v0_red_store::t_13_restart_equivalence_after_abrupt_drop
        PASS [   0.011s] (691/808) contextra-store::core v0_red_store::t_scan_1_blind_scanner_must_not_mint_valid_witness
        PASS [   0.013s] (692/808) contextra-store::core vfs_sstable_recovery_lifecycle::test_fault_vfs_rename_failure_cleans_up_tmp
        PASS [   0.015s] (693/808) contextra-store::core vfs_sstable_recovery_lifecycle::test_sstable_lifecycle_on_vfs
        PASS [   0.021s] (694/808) contextra-store::core vfs_write_private::ersetzen_haelt_0600_und_hinterlaesst_keine_temp_datei
        PASS [   0.022s] (695/808) contextra-store::core vfs_write_private::private_datei_hat_modus_0600_und_inhalt
        PASS [  16.821s] (696/808) contextra-store::core wal_crash_tail::b08_crashpunkte_verlieren_nie_bestaetigte_commits
        PASS [   0.091s] (697/808) contextra-store::core wal_crash_tail::b08_genulltes_neuestes_segment_jeder_laenge_oeffnet
        PASS [   0.037s] (698/808) contextra-store::core wal_crash_tail::b08_nicht_null_bytes_ohne_header_bleiben_fail_closed
        PASS [   1.171s] (699/808) contextra-store::core wal_crash_tail::b526_buffered_rotation_macht_das_abgeloeste_segment_dauerhaft
        PASS [   0.029s] (700/808) contextra-store::core wal_crash_tail::enospc_beim_anhang_im_vorgefuellten_bereich
        PASS [   0.045s] (701/808) contextra-store::core wal_crash_tail::enospc_beim_wachstum_des_segments
        PASS [   0.056s] (702/808) contextra-store::core wal_header_lost::zeroed_wal_header_with_frames_stays_fail_closed
        PASS [   0.142s] (703/808) contextra-store::core wal_mfw5_v0_red::v0_red_mfw5_ambiguous_tail_quarantines_instead_of_silent_drop
        PASS [   0.067s] (704/808) contextra-store::core wal_mfw5_v0_red::v0_red_mfw5_ambiguous_tail_under_fail_policy_errors
        PASS [   0.038s] (705/808) contextra-store::core wal_mfw5_v0_red::v0_red_mfw5_new_store_writes_mfw5_header
        PASS [   0.076s] (706/808) contextra-store::core wal_repair::repair_wal_kuerzt_abgerissenen_tail_nach_close_und_liefert_open_report
        PASS [   0.028s] (707/808) contextra-store::core wal_repair::repair_wal_lehnt_offene_instanz_mit_already_locked_ab
        PASS [   0.022s] (708/808) contextra-store::core wal_reserve::ohne_platz_fuer_reserve_oeffnet_der_store_read_only
        PASS [   0.050s] (709/808) contextra-store::core wal_reserve::reserve_entsteht_neu_und_writes_laufen_weiter
        PASS [   0.095s] (710/808) contextra-store::core wal_reserve::wal_enospc_mit_reserve_wird_read_only_statt_poisoned
        PASS [   0.023s] (711/808) contextra-store::core wal_sync_wahl::wal_sync_waehlt_nach_dateiwachstum
        PASS [   0.051s] (712/808) contextra-store::core wal_systematic_crash::crash_exactly_at_fsync_after_commit_marker
        PASS [   0.877s] (713/808) contextra-store::core wal_systematic_crash::systematic_crash_at_every_wal_io_point
        PASS [   0.325s] (714/808) contextra-store::core wal_truncate_ordering::proof_concurrent_flush_and_truncate_no_panic
        PASS [   0.432s] (715/808) contextra-store::core wps_erase_segments::erase_document_purges_vector_and_text_segments
        PASS [   0.454s] (716/808) contextra-store::core wps_erase_segments::purge_flush_crash_after_manifest_before_sync_dir
        PASS [   0.498s] (717/808) contextra-store::core wps_erase_segments::purge_flush_crash_after_segments_before_manifest
        PASS [   0.438s] (718/808) contextra-store::core wps_erase_segments::seg_crash_between_manifest_and_unlink_resumes
        FAIL [   0.480s] (719/808) contextra-store::core wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes
  stdout ───

    running 1 test
    test wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes ... FAILED

    failures:

    failures:
        wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 420 filtered out; finished in 0.47s

  stderr ───

    thread 'wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes' panicked at crates/contextra-store/tests/core/wps_erase_segments.rs:578:50:
    called `Result::unwrap()` on an `Err` value: Busy { active: 2 }
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.437s] (720/808) contextra-store::core wps_erase_segments::seg_crash_between_unlink_and_sync_dir_resumes
        PASS [   0.347s] (721/808) contextra-store::core wps_erase_segments::seg_lease_blocks_unlink_until_released
        PASS [   0.642s] (722/808) contextra-store::core wps_erase_segments::seg_rewrite_bundles_jobs_with_started_purge
        PASS [   0.494s] (723/808) contextra-store::core wps_erase_segments::seg_rewrite_enospc_is_pending_never_sealed
        PASS [   0.678s] (724/808) contextra-store::core wps_erase_segments::t_seg_4_restore_after_erase_equals_replay
        PASS [   0.255s] (725/808) contextra-store::core wps_erase_segments::t_seg_5_restricted_job_keeps_view_after_crash
        PASS [   0.285s] (726/808) contextra-store::core wps_flush_delta::crash_flush_after_manifest_before_sync_dir
        PASS [   0.382s] (727/808) contextra-store::core wps_flush_delta::crash_flush_after_segments_before_manifest
        PASS [   2.313s] (728/808) contextra-store::core wps_flush_delta::t_flush_1_flush_cost_scales_with_delta
        PASS [   3.949s] (729/808) contextra-store::core wps_flush_delta::t_flush_2_chain_merge_keeps_chain_le_8
        PASS [   0.426s] (730/808) contextra-store::core wps_segment_lifecycle::t_apply_3_replay_over_budget_flushes_or_errors
        PASS [   0.814s] (731/808) contextra-store::core wps_segment_lifecycle::t_enc_1_encrypted_store_segments_contain_no_plaintext_terms
        PASS [   0.145s] (732/808) contextra-store::core wps_segment_lifecycle::t_gate_1_gated_slot_has_no_payload_in_segment
        PASS [   1.018s] (733/808) contextra-store::core wps_segment_lifecycle::t_gc_1_data_dir_bounded_after_n_flushes
        PASS [   0.045s] (734/808) contextra-store::core wps_segment_lifecycle::t_inv_1_data_dir_inventory_cleans_orphan_derived_files
        PASS [   0.138s] (735/808) contextra-store::core wps_segment_lifecycle::t_inv_1_open_removes_wal_segments_below_checkpoint
        PASS [   0.039s] (736/808) contextra-store::core wps_segment_lifecycle::t_inv_1_open_reports_quarantine_files
        PASS [   0.138s] (737/808) contextra-store::core wps_segment_lifecycle::t_seg_1_reopen_restores_views_from_segments
        PASS [   0.207s] (738/808) contextra-store::core wps_segment_lifecycle::t_seg_2_no_double_apply_after_restore
        FAIL [   0.147s] (739/808) contextra-store::core wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error
  stdout ───

    running 1 test
    test wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error ... FAILED

    failures:

    failures:
        wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 420 filtered out; finished in 0.14s

  stderr ───

    thread 'wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error' panicked at crates/contextra-store/tests/core/wps_segment_lifecycle.rs:602:5:
    T-SEG-3: erwartet SegmentCorrupt, erhalten None
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.323s] (740/808) contextra-store::core wps_wal_hot_path::t_wal_1_one_fsync_per_batch_one_open_per_segment
        PASS [  23.824s] (741/808) contextra-store::differential campaign_prop_lsm_ops::prop_campaign_lsm_differential_simulation
        PASS [   0.040s] (742/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_prefix_bound_overflow
        PASS [   0.037s] (743/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_scan_ordering_inversion
        PASS [   0.030s] (744/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_uncommitted_rollback_leakage
        PASS [  33.515s] (745/808) contextra-store::differential proptest_model_based::prop_model_based_lsm_simulation
        PASS [   0.109s] (746/808) contextra-store::differential proptest_model_based::test_failing_proptest_sequence
        PASS [  22.086s] (747/808) contextra-store::differential redb_operation_sequence::differential_lsm_vs_redb
        PASS [   2.387s] (748/808) contextra-store::differential redb_operation_sequence::differential_redb_concurrent_compaction_under_load
        PASS [   8.138s] (749/808) contextra-store::differential redb_operation_sequence::differential_redb_under_memory_pressure_large_values
        PASS [   1.159s] (750/808) contextra-store::differential redb_operation_sequence::ops_debug_output_is_bounded
        PASS [   0.020s] (751/808) contextra-store::fault b514_manifest_poison::b514_manifest_partial_write_poisons_manifest_and_health
        PASS [   0.014s] (752/808) contextra-store::fault b55c_hardening::b55c_recovery_cleanup_syncs_dir_and_counts_failure
        PASS [   0.013s] (753/808) contextra-store::fault b55c_hardening::b55c_sstable_finish_wraps_post_rename_sync_dir_as_replaced_sync_open
        PASS [   0.022s] (754/808) contextra-store::fault b55c_hardening::recovery_stale_wal_sync_dir_fehler_zaehlt_in_open_report
        PASS [   0.193s] (755/808) contextra-store::fault commit_core_batch_rollback::test_batch_rollback_does_not_truncate_valid_history
        PASS [   0.019s] (756/808) contextra-store::fault create_collection_atomic::create_collection_validates_binding_fields
        PASS [   2.689s] (757/808) contextra-store::fault create_collection_atomic::p6_ingest_create_collection_matrix_positive_control
        PASS [   2.265s] (758/808) contextra-store::fault create_collection_atomic::p6_ingest_create_collection_prefix_matrix
        PASS [   0.050s] (759/808) contextra-store::fault disk_full_during_write::test_disk_full_during_embedding_write_leaves_no_phantom_state
        PASS [   0.029s] (760/808) contextra-store::fault durability_outcome_typed::failed_fsync_reports_unknown_then_poisoned_and_close_fails_closed
        PASS [   0.027s] (761/808) contextra-store::fault durability_outcome_typed::second_open_is_a_typed_lock_error
        PASS [   0.140s] (762/808) contextra-store::fault gen_cutover::cutover_moves_referenced_records_and_survives_reopen
        PASS [   0.105s] (763/808) contextra-store::fault gen_cutover::failed_cutover_frame_leaves_old_generation_and_removes_stage
        PASS [   0.065s] (764/808) contextra-store::fault gen_cutover::stale_cutover_is_rejected
        PASS [   0.112s] (765/808) contextra-store::fault group_commit_actor::durable_group_reports_committed_when_next_fails
        PASS [   0.111s] (766/808) contextra-store::fault group_commit_actor::failed_group_append_outcomes_agree_with_restart
        PASS [   0.107s] (767/808) contextra-store::fault group_commit_actor::parallel_commits_all_durable_after_reopen
        PASS [   0.337s] (768/808) contextra-store::fault group_commit_actor::torn_write_tail_is_cut_and_never_acked
        PASS [   0.011s] (769/808) contextra-store::fault replaced_sync_open::copy_durable_fehler_vor_rename_ist_nicht_ersetzt
        PASS [   0.012s] (770/808) contextra-store::fault replaced_sync_open::copy_durable_sync_dir_fehler_ist_ersetzt_sync_offen
        PASS [   0.042s] (771/808) contextra-store::fault st_befunde_fault::st06_poison_blocks_flush
        PASS [   0.212s] (772/808) contextra-store::fault t_apply_1_replay_over_budget::v0_red_t_apply_1_replay_over_budget_must_not_silently_exceed_ram_limit
        PASS [   0.101s] (773/808) contextra-store::fault t_out_1_flusher_drop::v0_red_t_out_1_flusher_drop_after_sync_reports_outcome_unknown
        PASS [   0.012s] (774/808) contextra-store::fault v3_actor_faults::d92_rejects_legacy_store_without_touching_directory
        PASS [   0.045s] (775/808) contextra-store::fault v3_actor_faults::f14_enospc_on_flush_enters_read_only_degraded_while_reads_and_erase_work
        PASS [   0.106s] (776/808) contextra-store::fault v3_actor_faults::i12_wal_checkpoint_truncation_detected_fail_stop
        PASS [   0.042s] (777/808) contextra-store::fault v3_actor_faults::t_apply_2_invariant_violation_fails_open_with_wal_apply_failed
        PASS [   0.100s] (778/808) contextra-store::fault v3_actor_faults::v4_fused_flush_persists_time_index_for_restart_without_wal_replay
        PASS [   0.109s] (779/808) contextra-store::fault wal_write_failure_recovery::wal_write_failure_poisons_and_reopen_recovers
        PASS [   0.017s] (780/808) contextra-store::loom_txn normal_tests::test_concurrent_snapshot_registry_stress
        PASS [   0.010s] (781/808) contextra-store::loom_txn normal_tests::test_pin_current_and_gc_horizon_contract
        PASS [   0.549s] (782/808) contextra-store::proc_fd_exhaustion test_recovery_fd_exhaustion_regression
        FAIL [  10.063s] (783/808) contextra-store::proc_resource_leaks t_replay_rss_1_streaming_replay_bounded
  stdout ───

    running 1 test
    T-REPLAY-RSS-1: WAL 256 MiB, Frames 1024, RSS-Delta 91 MiB
    test t_replay_rss_1_streaming_replay_bounded ... FAILED

    failures:

    failures:
        t_replay_rss_1_streaming_replay_bounded

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 10.01s

  stderr ───

    thread 't_replay_rss_1_streaming_replay_bounded' panicked at crates/contextra-store/tests/proc_resource_leaks.rs:248:5:
    Replay-RSS-Delta 91 MiB ≥ 64 MiB bei 256 MiB WAL
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   7.503s] (784/808) contextra-store::proc_resource_leaks test_file_descriptor_leak_on_repeated_open_close
        PASS [  27.300s] (785/808) contextra-store::proc_resource_leaks test_memory_rss_footprint_under_continuous_load
        PASS [   4.346s] (786/808) contextra-store::scan_alloc borrowing_scan_differenztest_gegen_scan_range
        PASS [   0.273s] (787/808) contextra-store::scan_alloc scan_10k_ohne_allokation
        PASS [   0.226s] (788/808) contextra-store::scan_alloc seek_springt_und_liefert_reihenfolge
        PASS [   0.027s] (789/808) contextra-store::stress campaign_stress_store::test_campaign_cancel_safety_intent_locks
        PASS [   0.906s] (790/808) contextra-store::stress campaign_stress_store::test_campaign_commit_rollback_flush_interleaving_32_tasks
        PASS [   0.226s] (791/808) contextra-store::stress campaign_stress_store::test_campaign_group_commit_stress_200_tasks
        PASS [   2.962s] (792/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_bloomfilter_bitflip
        PASS [   3.634s] (793/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_datablock_bitflip
        PASS [   3.253s] (794/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_index_bitflip
        PASS [   3.290s] (795/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_trailer_bitflip
        PASS [   0.828s] (796/808) contextra-store::stress chaos_memory_pressure::test_chaos_memory_pressure_sequential_and_concurrent
        PASS [   1.882s] (797/808) contextra-store::stress chaos_power_cut::test_chaos_power_cut_sigkill_recovery
        PASS [   0.297s] (798/808) contextra-store::stress chaos_task_massacre::test_chaos_task_massacre
        PASS [  15.227s] (799/808) contextra-store::stress wal_recovery_runtime_stall::test_wal_recovery_linear_throughput_no_runtime_stall
        PASS [   0.010s] (800/808) contextra-store::sync_facade mutex_serialisiert_zwei_schreiber
        PASS [   0.010s] (801/808) contextra-store::sync_facade rwlock_liest_geschriebenen_wert
        PASS [   0.009s] (802/808) contextra-store::sync_facade try_lock_scheitert_bei_gehaltenem_guard
        PASS [   0.010s] (803/808) contextra-store::txn campaign_cov_tx_buffer_reap::test_tx_buffer_reap_orphans_bounded_exact_capping_and_time_injection
        PASS [   0.010s] (804/808) contextra-store::txn tx_buffer_byte_budget::tx_buffer_byte_budget_exceeded
        PASS [   0.010s] (805/808) contextra-store::txn tx_buffer_byte_budget::tx_buffer_byte_budget_freed_on_drain_discard_reap
        PASS [   0.010s] (806/808) contextra-store::txn tx_buffer_kv::budget_rejection_leaves_no_key_tracking
        PASS [   0.049s] (807/808) contextra-store::txn tx_buffer_kv::no_budget_or_key_drift
        PASS [   0.010s] (808/808) contextra-store::txn tx_buffer_kv::reap_removes_key_tracking
────────────
     Summary [ 673.954s] 808 tests run: 802 passed, 6 failed, 14 skipped
        FAIL [   1.721s] (383/808) contextra-store::core crash_recovery::crash_open_10k_frames_unter_500ms
        FAIL [   0.439s] (449/808) contextra-store::core erasure_crash_phases::crash_after_purge_before_seal_resumes_erase
        FAIL [   0.096s] (575/808) contextra-store::core open_preflight_race::veraltete_vorpruefung_ueberspringt_keine_open_inventur
        FAIL [   0.480s] (719/808) contextra-store::core wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes
        FAIL [   0.147s] (739/808) contextra-store::core wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error
        FAIL [  10.063s] (783/808) contextra-store::proc_resource_leaks t_replay_rss_1_streaming_replay_bounded
error: test run failed
```

## `stress__store__t2n_3` - FAIL

808 Tests (t2n#3), 6 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.014s] (676/808) contextra-store::core tmpfs_klasse::tmpfs_mit_optin_laesst_sich_oeffnen
        PASS [   0.011s] (677/808) contextra-store::core tmpfs_klasse::tmpfs_wird_ohne_optin_abgelehnt
        PASS [   0.090s] (678/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_atomicity
        PASS [   0.124s] (679/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_atomicity_under_contention
        PASS [   0.012s] (680/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_default_trait_removed
        PASS [   0.126s] (681/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_sees_uncommitted_staged_write
        PASS [   0.012s] (682/808) contextra-store::core toctou_put_if_absent::proof_trait_default_removed
        PASS [   0.213s] (683/808) contextra-store::core tombstone_scan::test_scan_prefix_all_deleted_returns_empty
        PASS [   0.137s] (684/808) contextra-store::core tombstone_scan::test_scan_prefix_excludes_tombstones
        PASS [   0.459s] (685/808) contextra-store::core tombstone_scan::test_scan_prefix_excludes_tombstones_after_flush
        PASS [   0.796s] (686/808) contextra-store::core v0_red_store::restart_without_rebuild
        PASS [   0.387s] (687/808) contextra-store::core v0_red_store::t_13_restart_equivalence_after_abrupt_drop
        PASS [   0.011s] (688/808) contextra-store::core v0_red_store::t_scan_1_blind_scanner_must_not_mint_valid_witness
        PASS [   0.013s] (689/808) contextra-store::core vfs_sstable_recovery_lifecycle::test_fault_vfs_rename_failure_cleans_up_tmp
        PASS [   0.014s] (690/808) contextra-store::core vfs_sstable_recovery_lifecycle::test_sstable_lifecycle_on_vfs
        PASS [   0.074s] (691/808) contextra-store::core vfs_write_private::ersetzen_haelt_0600_und_hinterlaesst_keine_temp_datei
        PASS [   0.032s] (692/808) contextra-store::core vfs_write_private::private_datei_hat_modus_0600_und_inhalt
        PASS [  64.900s] (693/808) contextra-store::core model_based_mvcc_flush::prop_model_based_mvcc_flush_simulation
        PASS [   0.106s] (694/808) contextra-store::core wal_crash_tail::b08_genulltes_neuestes_segment_jeder_laenge_oeffnet
        PASS [   0.040s] (695/808) contextra-store::core wal_crash_tail::b08_nicht_null_bytes_ohne_header_bleiben_fail_closed
        PASS [  26.748s] (696/808) contextra-store::core tenant_scoped_storage::scan_prefix_never_crosses_tenant_boundary
        PASS [   0.036s] (697/808) contextra-store::core wal_crash_tail::enospc_beim_anhang_im_vorgefuellten_bereich
        PASS [   0.047s] (698/808) contextra-store::core wal_crash_tail::enospc_beim_wachstum_des_segments
        PASS [   0.100s] (699/808) contextra-store::core wal_header_lost::zeroed_wal_header_with_frames_stays_fail_closed
        PASS [   0.274s] (700/808) contextra-store::core wal_mfw5_v0_red::v0_red_mfw5_ambiguous_tail_quarantines_instead_of_silent_drop
        PASS [   0.118s] (701/808) contextra-store::core wal_mfw5_v0_red::v0_red_mfw5_ambiguous_tail_under_fail_policy_errors
        PASS [   0.075s] (702/808) contextra-store::core wal_mfw5_v0_red::v0_red_mfw5_new_store_writes_mfw5_header
        PASS [   1.422s] (703/808) contextra-store::core wal_crash_tail::b526_buffered_rotation_macht_das_abgeloeste_segment_dauerhaft
        PASS [   0.177s] (704/808) contextra-store::core wal_repair::repair_wal_kuerzt_abgerissenen_tail_nach_close_und_liefert_open_report
        PASS [   0.095s] (705/808) contextra-store::core wal_repair::repair_wal_lehnt_offene_instanz_mit_already_locked_ab
        PASS [   0.024s] (706/808) contextra-store::core wal_reserve::ohne_platz_fuer_reserve_oeffnet_der_store_read_only
        PASS [   0.056s] (707/808) contextra-store::core wal_reserve::reserve_entsteht_neu_und_writes_laufen_weiter
        PASS [   0.027s] (708/808) contextra-store::core wal_sync_wahl::wal_sync_waehlt_nach_dateiwachstum
        PASS [   0.107s] (709/808) contextra-store::core wal_reserve::wal_enospc_mit_reserve_wird_read_only_statt_poisoned
        PASS [   0.110s] (710/808) contextra-store::core wal_systematic_crash::crash_exactly_at_fsync_after_commit_marker
        PASS [   2.046s] (711/808) contextra-store::core wal_systematic_crash::systematic_crash_at_every_wal_io_point
        PASS [  17.588s] (712/808) contextra-store::core wal_crash_tail::b08_crashpunkte_verlieren_nie_bestaetigte_commits
        PASS [  84.261s] (713/808) contextra-store::core sstable_audit::test_sstable_truncation_all_byte_positions
        PASS [   0.338s] (714/808) contextra-store::core wal_truncate_ordering::proof_concurrent_flush_and_truncate_no_panic
        PASS [   0.852s] (715/808) contextra-store::core wps_erase_segments::erase_document_purges_vector_and_text_segments
        PASS [   0.912s] (716/808) contextra-store::core wps_erase_segments::seg_crash_between_manifest_and_unlink_resumes
        PASS [   0.936s] (717/808) contextra-store::core wps_erase_segments::purge_flush_crash_after_manifest_before_sync_dir
        PASS [   1.033s] (718/808) contextra-store::core wps_erase_segments::purge_flush_crash_after_segments_before_manifest
        PASS [   0.709s] (719/808) contextra-store::core wps_erase_segments::seg_lease_blocks_unlink_until_released
        PASS [   1.145s] (720/808) contextra-store::core wps_erase_segments::seg_crash_between_unlink_and_sync_dir_resumes
        FAIL [   1.226s] (721/808) contextra-store::core wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes
  stdout ───

    running 1 test
    test wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes ... FAILED

    failures:

    failures:
        wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 420 filtered out; finished in 1.21s

  stderr ───

    thread 'wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes' panicked at crates/contextra-store/tests/core/wps_erase_segments.rs:578:50:
    called `Result::unwrap()` on an `Err` value: Busy { active: 2 }
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   1.236s] (722/808) contextra-store::core wps_erase_segments::seg_rewrite_bundles_jobs_with_started_purge
        PASS [   0.493s] (723/808) contextra-store::core wps_erase_segments::t_seg_5_restricted_job_keeps_view_after_crash
        PASS [   1.112s] (724/808) contextra-store::core wps_erase_segments::seg_rewrite_enospc_is_pending_never_sealed
        PASS [   0.580s] (725/808) contextra-store::core wps_flush_delta::crash_flush_after_manifest_before_sync_dir
        PASS [   0.836s] (726/808) contextra-store::core wps_flush_delta::crash_flush_after_segments_before_manifest
        PASS [   1.465s] (727/808) contextra-store::core wps_erase_segments::t_seg_4_restore_after_erase_equals_replay
        PASS [   0.885s] (728/808) contextra-store::core wps_segment_lifecycle::t_apply_3_replay_over_budget_flushes_or_errors
        PASS [   1.001s] (729/808) contextra-store::core wps_segment_lifecycle::t_enc_1_encrypted_store_segments_contain_no_plaintext_terms
        PASS [   0.412s] (730/808) contextra-store::core wps_segment_lifecycle::t_gate_1_gated_slot_has_no_payload_in_segment
        PASS [   0.090s] (731/808) contextra-store::core wps_segment_lifecycle::t_inv_1_data_dir_inventory_cleans_orphan_derived_files
        PASS [   0.209s] (732/808) contextra-store::core wps_segment_lifecycle::t_inv_1_open_removes_wal_segments_below_checkpoint
        PASS [   0.050s] (733/808) contextra-store::core wps_segment_lifecycle::t_inv_1_open_reports_quarantine_files
        PASS [   0.268s] (734/808) contextra-store::core wps_segment_lifecycle::t_seg_1_reopen_restores_views_from_segments
        PASS [   2.906s] (735/808) contextra-store::core wps_flush_delta::t_flush_1_flush_cost_scales_with_delta
        PASS [   0.452s] (736/808) contextra-store::core wps_segment_lifecycle::t_seg_2_no_double_apply_after_restore
        FAIL [   0.318s] (737/808) contextra-store::core wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error
  stdout ───

    running 1 test
    test wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error ... FAILED

    failures:

    failures:
        wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 420 filtered out; finished in 0.31s

  stderr ───

    thread 'wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error' panicked at crates/contextra-store/tests/core/wps_segment_lifecycle.rs:602:5:
    T-SEG-3: erwartet SegmentCorrupt, erhalten None
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.326s] (738/808) contextra-store::core wps_wal_hot_path::t_wal_1_one_fsync_per_batch_one_open_per_segment
        PASS [   0.065s] (739/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_prefix_bound_overflow
        PASS [   0.062s] (740/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_scan_ordering_inversion
        PASS [   0.043s] (741/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_uncommitted_rollback_leakage
        PASS [   2.164s] (742/808) contextra-store::core wps_segment_lifecycle::t_gc_1_data_dir_bounded_after_n_flushes
        PASS [   0.207s] (743/808) contextra-store::differential proptest_model_based::test_failing_proptest_sequence
        PASS [   8.558s] (744/808) contextra-store::core wps_flush_delta::t_flush_2_chain_merge_keeps_chain_le_8
        PASS [   4.730s] (745/808) contextra-store::differential redb_operation_sequence::differential_redb_concurrent_compaction_under_load
        PASS [  14.282s] (746/808) contextra-store::differential redb_operation_sequence::differential_redb_under_memory_pressure_large_values
        PASS [   1.115s] (747/808) contextra-store::differential redb_operation_sequence::ops_debug_output_is_bounded
        PASS [   0.020s] (748/808) contextra-store::fault b514_manifest_poison::b514_manifest_partial_write_poisons_manifest_and_health
        PASS [   0.014s] (749/808) contextra-store::fault b55c_hardening::b55c_recovery_cleanup_syncs_dir_and_counts_failure
        PASS [   0.012s] (750/808) contextra-store::fault b55c_hardening::b55c_sstable_finish_wraps_post_rename_sync_dir_as_replaced_sync_open
        PASS [   0.021s] (751/808) contextra-store::fault b55c_hardening::recovery_stale_wal_sync_dir_fehler_zaehlt_in_open_report
        PASS [   0.069s] (752/808) contextra-store::fault commit_core_batch_rollback::test_batch_rollback_does_not_truncate_valid_history
        PASS [   0.017s] (753/808) contextra-store::fault create_collection_atomic::create_collection_validates_binding_fields
        PASS [   2.320s] (754/808) contextra-store::fault create_collection_atomic::p6_ingest_create_collection_matrix_positive_control
        PASS [   2.234s] (755/808) contextra-store::fault create_collection_atomic::p6_ingest_create_collection_prefix_matrix
        PASS [   0.097s] (756/808) contextra-store::fault disk_full_during_write::test_disk_full_during_embedding_write_leaves_no_phantom_state
        PASS [   0.058s] (757/808) contextra-store::fault durability_outcome_typed::failed_fsync_reports_unknown_then_poisoned_and_close_fails_closed
        PASS [   0.049s] (758/808) contextra-store::fault durability_outcome_typed::second_open_is_a_typed_lock_error
        PASS [   0.361s] (759/808) contextra-store::fault gen_cutover::cutover_moves_referenced_records_and_survives_reopen
        PASS [   0.194s] (760/808) contextra-store::fault gen_cutover::failed_cutover_frame_leaves_old_generation_and_removes_stage
        PASS [   0.115s] (761/808) contextra-store::fault gen_cutover::stale_cutover_is_rejected
        PASS [   0.215s] (762/808) contextra-store::fault group_commit_actor::durable_group_reports_committed_when_next_fails
        PASS [   0.226s] (763/808) contextra-store::fault group_commit_actor::failed_group_append_outcomes_agree_with_restart
        PASS [   0.232s] (764/808) contextra-store::fault group_commit_actor::parallel_commits_all_durable_after_reopen
        PASS [   0.691s] (765/808) contextra-store::fault group_commit_actor::torn_write_tail_is_cut_and_never_acked
        PASS [   0.011s] (766/808) contextra-store::fault replaced_sync_open::copy_durable_fehler_vor_rename_ist_nicht_ersetzt
        PASS [   0.011s] (767/808) contextra-store::fault replaced_sync_open::copy_durable_sync_dir_fehler_ist_ersetzt_sync_offen
        PASS [   0.075s] (768/808) contextra-store::fault st_befunde_fault::st06_poison_blocks_flush
        PASS [   0.416s] (769/808) contextra-store::fault t_apply_1_replay_over_budget::v0_red_t_apply_1_replay_over_budget_must_not_silently_exceed_ram_limit
        PASS [   0.209s] (770/808) contextra-store::fault t_out_1_flusher_drop::v0_red_t_out_1_flusher_drop_after_sync_reports_outcome_unknown
        PASS [   0.012s] (771/808) contextra-store::fault v3_actor_faults::d92_rejects_legacy_store_without_touching_directory
        PASS [   0.099s] (772/808) contextra-store::fault v3_actor_faults::f14_enospc_on_flush_enters_read_only_degraded_while_reads_and_erase_work
        PASS [   0.251s] (773/808) contextra-store::fault v3_actor_faults::i12_wal_checkpoint_truncation_detected_fail_stop
        PASS [   0.071s] (774/808) contextra-store::fault v3_actor_faults::t_apply_2_invariant_violation_fails_open_with_wal_apply_failed
        PASS [   0.218s] (775/808) contextra-store::fault v3_actor_faults::v4_fused_flush_persists_time_index_for_restart_without_wal_replay
        PASS [   0.232s] (776/808) contextra-store::fault wal_write_failure_recovery::wal_write_failure_poisons_and_reopen_recovers
        PASS [   0.017s] (777/808) contextra-store::loom_txn normal_tests::test_concurrent_snapshot_registry_stress
        PASS [   0.010s] (778/808) contextra-store::loom_txn normal_tests::test_pin_current_and_gc_horizon_contract
        PASS [   1.228s] (779/808) contextra-store::proc_fd_exhaustion test_recovery_fd_exhaustion_regression
        PASS [  47.784s] (780/808) contextra-store::differential redb_operation_sequence::differential_lsm_vs_redb
        PASS [  52.845s] (781/808) contextra-store::differential campaign_prop_lsm_ops::prop_campaign_lsm_differential_simulation
        PASS [  68.778s] (782/808) contextra-store::differential proptest_model_based::prop_model_based_lsm_simulation
        FAIL [  10.700s] (783/808) contextra-store::proc_resource_leaks t_replay_rss_1_streaming_replay_bounded
  stdout ───

    running 1 test
    T-REPLAY-RSS-1: WAL 256 MiB, Frames 1024, RSS-Delta 91 MiB
    test t_replay_rss_1_streaming_replay_bounded ... FAILED

    failures:

    failures:
        t_replay_rss_1_streaming_replay_bounded

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 10.65s

  stderr ───

    thread 't_replay_rss_1_streaming_replay_bounded' panicked at crates/contextra-store/tests/proc_resource_leaks.rs:248:5:
    Replay-RSS-Delta 91 MiB ≥ 64 MiB bei 256 MiB WAL
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.710s] (784/808) contextra-store::scan_alloc scan_10k_ohne_allokation
        PASS [   0.377s] (785/808) contextra-store::scan_alloc seek_springt_und_liefert_reihenfolge
        PASS [   0.062s] (786/808) contextra-store::stress campaign_stress_store::test_campaign_cancel_safety_intent_locks
        PASS [   1.949s] (787/808) contextra-store::stress campaign_stress_store::test_campaign_commit_rollback_flush_interleaving_32_tasks
        PASS [   0.458s] (788/808) contextra-store::stress campaign_stress_store::test_campaign_group_commit_stress_200_tasks
        PASS [  11.073s] (789/808) contextra-store::scan_alloc borrowing_scan_differenztest_gegen_scan_range
        PASS [   8.513s] (790/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_bloomfilter_bitflip
        PASS [   7.741s] (791/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_index_bitflip
        PASS [   9.137s] (792/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_datablock_bitflip
        PASS [   1.779s] (793/808) contextra-store::stress chaos_memory_pressure::test_chaos_memory_pressure_sequential_and_concurrent
        PASS [   3.020s] (794/808) contextra-store::stress chaos_power_cut::test_chaos_power_cut_sigkill_recovery
        PASS [   0.717s] (795/808) contextra-store::stress chaos_task_massacre::test_chaos_task_massacre
        PASS [   7.313s] (796/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_trailer_bitflip
        PASS [  27.829s] (797/808) contextra-store::proc_resource_leaks test_file_descriptor_leak_on_repeated_open_close
        PASS [  41.862s] (798/808) contextra-store::proc_resource_leaks test_memory_rss_footprint_under_continuous_load
        PASS [  15.142s] (799/808) contextra-store::stress wal_recovery_runtime_stall::test_wal_recovery_linear_throughput_no_runtime_stall
        PASS [   0.010s] (800/808) contextra-store::sync_facade try_lock_scheitert_bei_gehaltenem_guard
        PASS [   0.010s] (801/808) contextra-store::txn campaign_cov_tx_buffer_reap::test_tx_buffer_reap_orphans_bounded_exact_capping_and_time_injection
        PASS [   0.010s] (802/808) contextra-store::sync_facade rwlock_liest_geschriebenen_wert
        PASS [   0.011s] (803/808) contextra-store::sync_facade mutex_serialisiert_zwei_schreiber
        PASS [   0.010s] (804/808) contextra-store::txn tx_buffer_byte_budget::tx_buffer_byte_budget_exceeded
        PASS [   0.010s] (805/808) contextra-store::txn tx_buffer_byte_budget::tx_buffer_byte_budget_freed_on_drain_discard_reap
        PASS [   0.010s] (806/808) contextra-store::txn tx_buffer_kv::budget_rejection_leaves_no_key_tracking
        PASS [   0.009s] (807/808) contextra-store::txn tx_buffer_kv::reap_removes_key_tracking
        PASS [   0.049s] (808/808) contextra-store::txn tx_buffer_kv::no_budget_or_key_drift
────────────
     Summary [ 425.361s] 808 tests run: 802 passed (1 slow), 6 failed, 14 skipped
        FAIL [   1.850s] (380/808) contextra-store::core crash_recovery::crash_open_10k_frames_unter_500ms
        FAIL [   0.921s] (447/808) contextra-store::core erasure_crash_phases::crash_after_purge_before_seal_resumes_erase
        FAIL [   0.093s] (572/808) contextra-store::core open_preflight_race::veraltete_vorpruefung_ueberspringt_keine_open_inventur
        FAIL [   1.226s] (721/808) contextra-store::core wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes
        FAIL [   0.318s] (737/808) contextra-store::core wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error
        FAIL [  10.700s] (783/808) contextra-store::proc_resource_leaks t_replay_rss_1_streaming_replay_bounded
error: test run failed
```

## `stress__store__par_4` - FAIL

808 Tests (par#4), 7 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 11 Waermepause(n): Zeitgrenzen in Tests nicht wertbar

```

    failures:
        wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 420 filtered out; finished in 1.10s

  stderr ───

    thread 'wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes' panicked at crates/contextra-store/tests/core/wps_erase_segments.rs:578:50:
    called `Result::unwrap()` on an `Err` value: Busy { active: 2 }
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   1.145s] (721/808) contextra-store::core wps_erase_segments::seg_rewrite_bundles_jobs_with_started_purge
        PASS [   1.230s] (722/808) contextra-store::core wps_erase_segments::purge_flush_crash_after_segments_before_manifest
        PASS [   0.884s] (723/808) contextra-store::core wps_erase_segments::t_seg_5_restricted_job_keeps_view_after_crash
        PASS [   0.995s] (724/808) contextra-store::core wps_flush_delta::crash_flush_after_manifest_before_sync_dir
        PASS [   1.393s] (725/808) contextra-store::core wps_erase_segments::seg_rewrite_enospc_is_pending_never_sealed
        PASS [   1.236s] (726/808) contextra-store::core wps_flush_delta::crash_flush_after_segments_before_manifest
        PASS [   0.354s] (727/808) contextra-store::core wps_segment_lifecycle::t_gate_1_gated_slot_has_no_payload_in_segment
        PASS [   0.125s] (728/808) contextra-store::core wps_segment_lifecycle::t_inv_1_data_dir_inventory_cleans_orphan_derived_files
        PASS [   1.282s] (729/808) contextra-store::core wps_segment_lifecycle::t_apply_3_replay_over_budget_flushes_or_errors
        PASS [   0.077s] (730/808) contextra-store::core wps_segment_lifecycle::t_inv_1_open_reports_quarantine_files
        PASS [   0.296s] (731/808) contextra-store::core wps_segment_lifecycle::t_inv_1_open_removes_wal_segments_below_checkpoint
        PASS [   1.113s] (732/808) contextra-store::core wps_segment_lifecycle::t_enc_1_encrypted_store_segments_contain_no_plaintext_terms
        PASS [   0.566s] (733/808) contextra-store::core wps_segment_lifecycle::t_seg_1_reopen_restores_views_from_segments
        PASS [   2.198s] (734/808) contextra-store::core wps_erase_segments::t_seg_4_restore_after_erase_equals_replay
        PASS [   0.080s] (735/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_prefix_bound_overflow
        FAIL [   0.566s] (736/808) contextra-store::core wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error
  stdout ───

    running 1 test
    test wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error ... FAILED

    failures:

    failures:
        wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 420 filtered out; finished in 0.55s

  stderr ───

    thread 'wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error' panicked at crates/contextra-store/tests/core/wps_segment_lifecycle.rs:602:5:
    T-SEG-3: erwartet SegmentCorrupt, erhalten None
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.752s] (737/808) contextra-store::core wps_segment_lifecycle::t_seg_2_no_double_apply_after_restore
        PASS [   0.071s] (738/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_scan_ordering_inversion
        PASS [   0.048s] (739/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_uncommitted_rollback_leakage
        PASS [   0.381s] (740/808) contextra-store::core wps_wal_hot_path::t_wal_1_one_fsync_per_batch_one_open_per_segment
        PASS [   0.274s] (741/808) contextra-store::differential proptest_model_based::test_failing_proptest_sequence
        PASS [   3.830s] (742/808) contextra-store::core wps_flush_delta::t_flush_1_flush_cost_scales_with_delta
        PASS [   3.269s] (743/808) contextra-store::core wps_segment_lifecycle::t_gc_1_data_dir_bounded_after_n_flushes
        PASS [   0.023s] (744/808) contextra-store::fault b514_manifest_poison::b514_manifest_partial_write_poisons_manifest_and_health
        PASS [   0.018s] (745/808) contextra-store::fault b55c_hardening::b55c_recovery_cleanup_syncs_dir_and_counts_failure
        PASS [   0.020s] (746/808) contextra-store::fault b55c_hardening::b55c_sstable_finish_wraps_post_rename_sync_dir_as_replaced_sync_open
        PASS [   0.027s] (747/808) contextra-store::fault b55c_hardening::recovery_stale_wal_sync_dir_fehler_zaehlt_in_open_report
        PASS [   0.084s] (748/808) contextra-store::fault commit_core_batch_rollback::test_batch_rollback_does_not_truncate_valid_history
        PASS [   0.024s] (749/808) contextra-store::fault create_collection_atomic::create_collection_validates_binding_fields
        PASS [   1.263s] (750/808) contextra-store::differential redb_operation_sequence::ops_debug_output_is_bounded

# [THERMAL] Pause bei 85.2 C >= 85.0 C

# [THERMAL] Fortgesetzt bei 76.9 C nach 13 s
        PASS [  15.736s] (751/808) contextra-store::fault create_collection_atomic::p6_ingest_create_collection_matrix_positive_control
        PASS [   0.095s] (752/808) contextra-store::fault disk_full_during_write::test_disk_full_during_embedding_write_leaves_no_phantom_state
        PASS [   0.046s] (753/808) contextra-store::fault durability_outcome_typed::failed_fsync_reports_unknown_then_poisoned_and_close_fails_closed

# [THERMAL] Pause bei 87.4 C >= 85.0 C
        PASS [   7.349s] (754/808) contextra-store::fault durability_outcome_typed::second_open_is_a_typed_lock_error
        PASS [  22.629s] (755/808) contextra-store::fault create_collection_atomic::p6_ingest_create_collection_prefix_matrix

# [THERMAL] Fortgesetzt bei 76.6 C nach 7 s
        PASS [  25.542s] (756/808) contextra-store::differential redb_operation_sequence::differential_redb_concurrent_compaction_under_load
        PASS [   0.191s] (757/808) contextra-store::fault gen_cutover::failed_cutover_frame_leaves_old_generation_and_removes_stage
        PASS [   0.106s] (758/808) contextra-store::fault gen_cutover::stale_cutover_is_rejected
        PASS [   0.303s] (759/808) contextra-store::fault gen_cutover::cutover_moves_referenced_records_and_survives_reopen
        PASS [   0.279s] (760/808) contextra-store::fault group_commit_actor::durable_group_reports_committed_when_next_fails
        PASS [   0.277s] (761/808) contextra-store::fault group_commit_actor::failed_group_append_outcomes_agree_with_restart
        PASS [   0.013s] (762/808) contextra-store::fault replaced_sync_open::copy_durable_fehler_vor_rename_ist_nicht_ersetzt
        PASS [   0.014s] (763/808) contextra-store::fault replaced_sync_open::copy_durable_sync_dir_fehler_ist_ersetzt_sync_offen
        PASS [   0.277s] (764/808) contextra-store::fault group_commit_actor::parallel_commits_all_durable_after_reopen
        PASS [   0.083s] (765/808) contextra-store::fault st_befunde_fault::st06_poison_blocks_flush
        PASS [   0.224s] (766/808) contextra-store::fault t_out_1_flusher_drop::v0_red_t_out_1_flusher_drop_after_sync_reports_outcome_unknown
        PASS [   0.013s] (767/808) contextra-store::fault v3_actor_faults::d92_rejects_legacy_store_without_touching_directory
        PASS [   0.099s] (768/808) contextra-store::fault v3_actor_faults::f14_enospc_on_flush_enters_read_only_degraded_while_reads_and_erase_work
        PASS [   0.411s] (769/808) contextra-store::fault t_apply_1_replay_over_budget::v0_red_t_apply_1_replay_over_budget_must_not_silently_exceed_ram_limit
        PASS [   0.089s] (770/808) contextra-store::fault v3_actor_faults::t_apply_2_invariant_violation_fails_open_with_wal_apply_failed
        PASS [   0.755s] (771/808) contextra-store::fault group_commit_actor::torn_write_tail_is_cut_and_never_acked
        PASS [   0.270s] (772/808) contextra-store::fault v3_actor_faults::i12_wal_checkpoint_truncation_detected_fail_stop
        PASS [   0.017s] (773/808) contextra-store::loom_txn normal_tests::test_concurrent_snapshot_registry_stress
        PASS [   0.011s] (774/808) contextra-store::loom_txn normal_tests::test_pin_current_and_gc_horizon_contract
        PASS [   0.195s] (775/808) contextra-store::fault v3_actor_faults::v4_fused_flush_persists_time_index_for_restart_without_wal_replay
        PASS [   0.202s] (776/808) contextra-store::fault wal_write_failure_recovery::wal_write_failure_poisons_and_reopen_recovers
        PASS [   1.198s] (777/808) contextra-store::proc_fd_exhaustion test_recovery_fd_exhaustion_regression
        PASS [  30.722s] (778/808) contextra-store::core wps_flush_delta::t_flush_2_chain_merge_keeps_chain_le_8
        FAIL [  30.606s] (779/808) contextra-store::differential redb_operation_sequence::differential_redb_under_memory_pressure_large_values
  stdout ───

    running 1 test

    running 1 test
    test redb_operation_sequence::differential_redb_under_memory_pressure_large_values ... FAILED

    failures:

    failures:
        redb_operation_sequence::differential_redb_under_memory_pressure_large_values

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 9 filtered out; finished in 30.56s

    test redb_operation_sequence::differential_redb_under_memory_pressure_large_values ... FAILED

    failures:

    failures:
        redb_operation_sequence::differential_redb_under_memory_pressure_large_values

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 9 filtered out; finished in 30.59s

  stderr ───

    thread 'redb_operation_sequence::differential_redb_under_memory_pressure_large_values' panicked at crates/contextra-store/tests/differential/redb_operation_sequence.rs:869:1:
    Test failed: Datenverzeichnis bereits in Benutzung: <REPO>/evidence/bench-20261221T042123Z-130c497d9/tmp/.tmpNW9SQ0 (Sperre nach 2000 ms nicht frei).
    minimal failing input: ops = Ops(len=44, first=[Flush Put(k9,v3769894) Scan Put(k16,v2589914) Pin Restart Pin Compact Flush Scan Put(k61,v3901673) Del(k49) Get(k44) Scan Del(k62) Restart Flush Scan Del(k4) Flush Get(k44) …])
    successes: 0
    local rejects: 0
    global rejects: 0

    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

    thread 'redb_operation_sequence::differential_redb_under_memory_pressure_large_values' panicked at crates/contextra-store/tests/differential/redb_operation_sequence.rs:906:5:
    Kindprozess fehlgeschlagen: exit status: 101
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        SLOW [> 60.000s] (───────) contextra-store::differential campaign_prop_lsm_ops::prop_campaign_lsm_differential_simulation
        SLOW [> 60.000s] (───────) contextra-store::differential redb_operation_sequence::differential_lsm_vs_redb
        PASS [  68.475s] (780/808) contextra-store::differential campaign_prop_lsm_ops::prop_campaign_lsm_differential_simulation
        PASS [  70.893s] (781/808) contextra-store::differential redb_operation_sequence::differential_lsm_vs_redb
        PASS [  86.050s] (782/808) contextra-store::differential proptest_model_based::prop_model_based_lsm_simulation
        FAIL [   9.743s] (783/808) contextra-store::proc_resource_leaks t_replay_rss_1_streaming_replay_bounded
  stdout ───

    running 1 test
    T-REPLAY-RSS-1: WAL 256 MiB, Frames 1024, RSS-Delta 91 MiB
    test t_replay_rss_1_streaming_replay_bounded ... FAILED

    failures:

    failures:
        t_replay_rss_1_streaming_replay_bounded

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 9.70s

  stderr ───

    thread 't_replay_rss_1_streaming_replay_bounded' panicked at crates/contextra-store/tests/proc_resource_leaks.rs:248:5:
    Replay-RSS-Delta 91 MiB ≥ 64 MiB bei 256 MiB WAL
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.053s] (784/808) contextra-store::stress campaign_stress_store::test_campaign_cancel_safety_intent_locks
        PASS [   0.498s] (785/808) contextra-store::scan_alloc seek_springt_und_liefert_reihenfolge
        PASS [   0.632s] (786/808) contextra-store::stress campaign_stress_store::test_campaign_group_commit_stress_200_tasks
        PASS [   1.212s] (787/808) contextra-store::scan_alloc scan_10k_ohne_allokation
        PASS [   3.449s] (788/808) contextra-store::stress campaign_stress_store::test_campaign_commit_rollback_flush_interleaving_32_tasks
        PASS [   3.528s] (789/808) contextra-store::stress chaos_memory_pressure::test_chaos_memory_pressure_sequential_and_concurrent
        PASS [   4.428s] (790/808) contextra-store::stress chaos_power_cut::test_chaos_power_cut_sigkill_recovery
        PASS [   0.905s] (791/808) contextra-store::stress chaos_task_massacre::test_chaos_task_massacre
        PASS [  12.822s] (792/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_bloomfilter_bitflip
        PASS [  12.810s] (793/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_index_bitflip
        PASS [  12.390s] (794/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_trailer_bitflip
        PASS [  13.968s] (795/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_datablock_bitflip
        PASS [  14.660s] (796/808) contextra-store::scan_alloc borrowing_scan_differenztest_gegen_scan_range
        PASS [  28.108s] (797/808) contextra-store::proc_resource_leaks test_file_descriptor_leak_on_repeated_open_close
        PASS [  38.852s] (798/808) contextra-store::proc_resource_leaks test_memory_rss_footprint_under_continuous_load
        PASS [  15.332s] (799/808) contextra-store::stress wal_recovery_runtime_stall::test_wal_recovery_linear_throughput_no_runtime_stall
        PASS [   0.014s] (800/808) contextra-store::txn campaign_cov_tx_buffer_reap::test_tx_buffer_reap_orphans_bounded_exact_capping_and_time_injection
        PASS [   0.014s] (801/808) contextra-store::sync_facade mutex_serialisiert_zwei_schreiber
        PASS [   0.014s] (802/808) contextra-store::txn tx_buffer_kv::budget_rejection_leaves_no_key_tracking
        PASS [   0.014s] (803/808) contextra-store::txn tx_buffer_byte_budget::tx_buffer_byte_budget_exceeded
        PASS [   0.014s] (804/808) contextra-store::txn tx_buffer_byte_budget::tx_buffer_byte_budget_freed_on_drain_discard_reap
        PASS [   0.014s] (805/808) contextra-store::sync_facade try_lock_scheitert_bei_gehaltenem_guard
        PASS [   0.015s] (806/808) contextra-store::sync_facade rwlock_liest_geschriebenen_wert
        PASS [   0.010s] (807/808) contextra-store::txn tx_buffer_kv::reap_removes_key_tracking
        PASS [   0.052s] (808/808) contextra-store::txn tx_buffer_kv::no_budget_or_key_drift
────────────
     Summary [ 490.347s] 808 tests run: 801 passed (6 slow), 7 failed, 14 skipped
        FAIL [   8.441s] (379/808) contextra-store::core crash_recovery::crash_open_10k_frames_unter_500ms
        FAIL [   1.135s] (445/808) contextra-store::core erasure_crash_phases::crash_after_purge_before_seal_resumes_erase
        FAIL [   0.104s] (569/808) contextra-store::core open_preflight_race::veraltete_vorpruefung_ueberspringt_keine_open_inventur
        FAIL [   1.123s] (720/808) contextra-store::core wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes
        FAIL [   0.566s] (736/808) contextra-store::core wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error
        FAIL [  30.606s] (779/808) contextra-store::differential redb_operation_sequence::differential_redb_under_memory_pressure_large_values
        FAIL [   9.743s] (783/808) contextra-store::proc_resource_leaks t_replay_rss_1_streaming_replay_bounded
error: test run failed
```

## `stress__store__t1_5` - FAIL

808 Tests (t1#5), 6 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar

```
        PASS [   0.040s] (676/808) contextra-store::core tenant_scoped_storage::verschachtelte_huellen_praefigieren_zweifach
        PASS [   0.130s] (677/808) contextra-store::core test_wp02_flush_mvcc_bug::test_flush_loses_old_mvcc_versions_bug
        PASS [   0.048s] (678/808) contextra-store::core tmp_file_naming_determinism::test_temp_file_naming_pattern_and_determinism
        PASS [   0.014s] (679/808) contextra-store::core tmpfs_klasse::tmpfs_mit_optin_laesst_sich_oeffnen
        PASS [   0.012s] (680/808) contextra-store::core tmpfs_klasse::tmpfs_wird_ohne_optin_abgelehnt
        PASS [   0.031s] (681/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_atomicity
        PASS [   0.041s] (682/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_atomicity_under_contention
        PASS [   0.011s] (683/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_default_trait_removed
        PASS [   0.039s] (684/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_sees_uncommitted_staged_write
        PASS [   0.012s] (685/808) contextra-store::core toctou_put_if_absent::proof_trait_default_removed
        PASS [   0.040s] (686/808) contextra-store::core tombstone_scan::test_scan_prefix_all_deleted_returns_empty
        PASS [   0.040s] (687/808) contextra-store::core tombstone_scan::test_scan_prefix_excludes_tombstones
        PASS [   0.095s] (688/808) contextra-store::core tombstone_scan::test_scan_prefix_excludes_tombstones_after_flush
        PASS [   0.218s] (689/808) contextra-store::core v0_red_store::restart_without_rebuild
        PASS [   0.125s] (690/808) contextra-store::core v0_red_store::t_13_restart_equivalence_after_abrupt_drop
        PASS [   0.011s] (691/808) contextra-store::core v0_red_store::t_scan_1_blind_scanner_must_not_mint_valid_witness
        PASS [   0.013s] (692/808) contextra-store::core vfs_sstable_recovery_lifecycle::test_fault_vfs_rename_failure_cleans_up_tmp
        PASS [   0.015s] (693/808) contextra-store::core vfs_sstable_recovery_lifecycle::test_sstable_lifecycle_on_vfs
        PASS [   0.030s] (694/808) contextra-store::core vfs_write_private::ersetzen_haelt_0600_und_hinterlaesst_keine_temp_datei
        PASS [   0.023s] (695/808) contextra-store::core vfs_write_private::private_datei_hat_modus_0600_und_inhalt
        PASS [  15.806s] (696/808) contextra-store::core wal_crash_tail::b08_crashpunkte_verlieren_nie_bestaetigte_commits
        PASS [   0.091s] (697/808) contextra-store::core wal_crash_tail::b08_genulltes_neuestes_segment_jeder_laenge_oeffnet
        PASS [   0.037s] (698/808) contextra-store::core wal_crash_tail::b08_nicht_null_bytes_ohne_header_bleiben_fail_closed
        PASS [   1.167s] (699/808) contextra-store::core wal_crash_tail::b526_buffered_rotation_macht_das_abgeloeste_segment_dauerhaft
        PASS [   0.029s] (700/808) contextra-store::core wal_crash_tail::enospc_beim_anhang_im_vorgefuellten_bereich
        PASS [   0.041s] (701/808) contextra-store::core wal_crash_tail::enospc_beim_wachstum_des_segments
        PASS [   0.057s] (702/808) contextra-store::core wal_header_lost::zeroed_wal_header_with_frames_stays_fail_closed
        PASS [   0.138s] (703/808) contextra-store::core wal_mfw5_v0_red::v0_red_mfw5_ambiguous_tail_quarantines_instead_of_silent_drop
        PASS [   0.068s] (704/808) contextra-store::core wal_mfw5_v0_red::v0_red_mfw5_ambiguous_tail_under_fail_policy_errors
        PASS [   0.039s] (705/808) contextra-store::core wal_mfw5_v0_red::v0_red_mfw5_new_store_writes_mfw5_header
        PASS [   0.076s] (706/808) contextra-store::core wal_repair::repair_wal_kuerzt_abgerissenen_tail_nach_close_und_liefert_open_report
        PASS [   0.029s] (707/808) contextra-store::core wal_repair::repair_wal_lehnt_offene_instanz_mit_already_locked_ab
        PASS [   0.022s] (708/808) contextra-store::core wal_reserve::ohne_platz_fuer_reserve_oeffnet_der_store_read_only
        PASS [   0.048s] (709/808) contextra-store::core wal_reserve::reserve_entsteht_neu_und_writes_laufen_weiter
        PASS [   0.091s] (710/808) contextra-store::core wal_reserve::wal_enospc_mit_reserve_wird_read_only_statt_poisoned
        PASS [   0.023s] (711/808) contextra-store::core wal_sync_wahl::wal_sync_waehlt_nach_dateiwachstum
        PASS [   0.054s] (712/808) contextra-store::core wal_systematic_crash::crash_exactly_at_fsync_after_commit_marker
        PASS [   0.916s] (713/808) contextra-store::core wal_systematic_crash::systematic_crash_at_every_wal_io_point
        PASS [   0.333s] (714/808) contextra-store::core wal_truncate_ordering::proof_concurrent_flush_and_truncate_no_panic
        PASS [   0.418s] (715/808) contextra-store::core wps_erase_segments::erase_document_purges_vector_and_text_segments
        PASS [   0.445s] (716/808) contextra-store::core wps_erase_segments::purge_flush_crash_after_manifest_before_sync_dir
        PASS [   0.503s] (717/808) contextra-store::core wps_erase_segments::purge_flush_crash_after_segments_before_manifest
        PASS [   0.449s] (718/808) contextra-store::core wps_erase_segments::seg_crash_between_manifest_and_unlink_resumes
        FAIL [   0.486s] (719/808) contextra-store::core wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes
  stdout ───

    running 1 test
    test wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes ... FAILED

    failures:

    failures:
        wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 420 filtered out; finished in 0.48s

  stderr ───

    thread 'wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes' panicked at crates/contextra-store/tests/core/wps_erase_segments.rs:578:50:
    called `Result::unwrap()` on an `Err` value: Busy { active: 2 }
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.464s] (720/808) contextra-store::core wps_erase_segments::seg_crash_between_unlink_and_sync_dir_resumes
        PASS [   0.341s] (721/808) contextra-store::core wps_erase_segments::seg_lease_blocks_unlink_until_released
        PASS [   0.516s] (722/808) contextra-store::core wps_erase_segments::seg_rewrite_bundles_jobs_with_started_purge
        PASS [   0.472s] (723/808) contextra-store::core wps_erase_segments::seg_rewrite_enospc_is_pending_never_sealed
        PASS [   0.834s] (724/808) contextra-store::core wps_erase_segments::t_seg_4_restore_after_erase_equals_replay
        PASS [   0.260s] (725/808) contextra-store::core wps_erase_segments::t_seg_5_restricted_job_keeps_view_after_crash
        PASS [   0.278s] (726/808) contextra-store::core wps_flush_delta::crash_flush_after_manifest_before_sync_dir
        PASS [   0.375s] (727/808) contextra-store::core wps_flush_delta::crash_flush_after_segments_before_manifest
        PASS [   2.297s] (728/808) contextra-store::core wps_flush_delta::t_flush_1_flush_cost_scales_with_delta
        PASS [   3.894s] (729/808) contextra-store::core wps_flush_delta::t_flush_2_chain_merge_keeps_chain_le_8
        PASS [   0.661s] (730/808) contextra-store::core wps_segment_lifecycle::t_apply_3_replay_over_budget_flushes_or_errors
        PASS [   0.813s] (731/808) contextra-store::core wps_segment_lifecycle::t_enc_1_encrypted_store_segments_contain_no_plaintext_terms
        PASS [   0.147s] (732/808) contextra-store::core wps_segment_lifecycle::t_gate_1_gated_slot_has_no_payload_in_segment
        PASS [   1.033s] (733/808) contextra-store::core wps_segment_lifecycle::t_gc_1_data_dir_bounded_after_n_flushes
        PASS [   0.045s] (734/808) contextra-store::core wps_segment_lifecycle::t_inv_1_data_dir_inventory_cleans_orphan_derived_files
        PASS [   0.119s] (735/808) contextra-store::core wps_segment_lifecycle::t_inv_1_open_removes_wal_segments_below_checkpoint
        PASS [   0.037s] (736/808) contextra-store::core wps_segment_lifecycle::t_inv_1_open_reports_quarantine_files
        PASS [   0.138s] (737/808) contextra-store::core wps_segment_lifecycle::t_seg_1_reopen_restores_views_from_segments
        PASS [   0.209s] (738/808) contextra-store::core wps_segment_lifecycle::t_seg_2_no_double_apply_after_restore
        FAIL [   0.150s] (739/808) contextra-store::core wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error
  stdout ───

    running 1 test
    test wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error ... FAILED

    failures:

    failures:
        wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 420 filtered out; finished in 0.14s

  stderr ───

    thread 'wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error' panicked at crates/contextra-store/tests/core/wps_segment_lifecycle.rs:602:5:
    T-SEG-3: erwartet SegmentCorrupt, erhalten None
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.152s] (740/808) contextra-store::core wps_wal_hot_path::t_wal_1_one_fsync_per_batch_one_open_per_segment
        PASS [  25.206s] (741/808) contextra-store::differential campaign_prop_lsm_ops::prop_campaign_lsm_differential_simulation
        PASS [   0.049s] (742/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_prefix_bound_overflow
        PASS [   0.042s] (743/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_scan_ordering_inversion
        PASS [   0.028s] (744/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_uncommitted_rollback_leakage
        PASS [  46.720s] (745/808) contextra-store::differential proptest_model_based::prop_model_based_lsm_simulation
        PASS [   0.104s] (746/808) contextra-store::differential proptest_model_based::test_failing_proptest_sequence
        PASS [  26.280s] (747/808) contextra-store::differential redb_operation_sequence::differential_lsm_vs_redb
        PASS [   2.347s] (748/808) contextra-store::differential redb_operation_sequence::differential_redb_concurrent_compaction_under_load
        PASS [   9.073s] (749/808) contextra-store::differential redb_operation_sequence::differential_redb_under_memory_pressure_large_values
        PASS [   1.105s] (750/808) contextra-store::differential redb_operation_sequence::ops_debug_output_is_bounded
        PASS [   0.019s] (751/808) contextra-store::fault b514_manifest_poison::b514_manifest_partial_write_poisons_manifest_and_health
        PASS [   0.014s] (752/808) contextra-store::fault b55c_hardening::b55c_recovery_cleanup_syncs_dir_and_counts_failure
        PASS [   0.012s] (753/808) contextra-store::fault b55c_hardening::b55c_sstable_finish_wraps_post_rename_sync_dir_as_replaced_sync_open
        PASS [   0.021s] (754/808) contextra-store::fault b55c_hardening::recovery_stale_wal_sync_dir_fehler_zaehlt_in_open_report
        PASS [   0.049s] (755/808) contextra-store::fault commit_core_batch_rollback::test_batch_rollback_does_not_truncate_valid_history
        PASS [   0.018s] (756/808) contextra-store::fault create_collection_atomic::create_collection_validates_binding_fields
        PASS [   2.431s] (757/808) contextra-store::fault create_collection_atomic::p6_ingest_create_collection_matrix_positive_control
        PASS [   2.363s] (758/808) contextra-store::fault create_collection_atomic::p6_ingest_create_collection_prefix_matrix
        PASS [   0.050s] (759/808) contextra-store::fault disk_full_during_write::test_disk_full_during_embedding_write_leaves_no_phantom_state
        PASS [   0.029s] (760/808) contextra-store::fault durability_outcome_typed::failed_fsync_reports_unknown_then_poisoned_and_close_fails_closed
        PASS [   0.036s] (761/808) contextra-store::fault durability_outcome_typed::second_open_is_a_typed_lock_error
        PASS [   0.134s] (762/808) contextra-store::fault gen_cutover::cutover_moves_referenced_records_and_survives_reopen
        PASS [   0.093s] (763/808) contextra-store::fault gen_cutover::failed_cutover_frame_leaves_old_generation_and_removes_stage
        PASS [   0.056s] (764/808) contextra-store::fault gen_cutover::stale_cutover_is_rejected
        PASS [   0.111s] (765/808) contextra-store::fault group_commit_actor::durable_group_reports_committed_when_next_fails
        PASS [   0.108s] (766/808) contextra-store::fault group_commit_actor::failed_group_append_outcomes_agree_with_restart
        PASS [   0.107s] (767/808) contextra-store::fault group_commit_actor::parallel_commits_all_durable_after_reopen
        PASS [   0.354s] (768/808) contextra-store::fault group_commit_actor::torn_write_tail_is_cut_and_never_acked
        PASS [   0.011s] (769/808) contextra-store::fault replaced_sync_open::copy_durable_fehler_vor_rename_ist_nicht_ersetzt
        PASS [   0.011s] (770/808) contextra-store::fault replaced_sync_open::copy_durable_sync_dir_fehler_ist_ersetzt_sync_offen
        PASS [   0.041s] (771/808) contextra-store::fault st_befunde_fault::st06_poison_blocks_flush
        PASS [   0.203s] (772/808) contextra-store::fault t_apply_1_replay_over_budget::v0_red_t_apply_1_replay_over_budget_must_not_silently_exceed_ram_limit
        PASS [   0.096s] (773/808) contextra-store::fault t_out_1_flusher_drop::v0_red_t_out_1_flusher_drop_after_sync_reports_outcome_unknown
        PASS [   0.012s] (774/808) contextra-store::fault v3_actor_faults::d92_rejects_legacy_store_without_touching_directory
        PASS [   0.048s] (775/808) contextra-store::fault v3_actor_faults::f14_enospc_on_flush_enters_read_only_degraded_while_reads_and_erase_work
        PASS [   0.103s] (776/808) contextra-store::fault v3_actor_faults::i12_wal_checkpoint_truncation_detected_fail_stop
        PASS [   0.042s] (777/808) contextra-store::fault v3_actor_faults::t_apply_2_invariant_violation_fails_open_with_wal_apply_failed
        PASS [   0.100s] (778/808) contextra-store::fault v3_actor_faults::v4_fused_flush_persists_time_index_for_restart_without_wal_replay
        PASS [   0.107s] (779/808) contextra-store::fault wal_write_failure_recovery::wal_write_failure_poisons_and_reopen_recovers
        PASS [   0.017s] (780/808) contextra-store::loom_txn normal_tests::test_concurrent_snapshot_registry_stress
        PASS [   0.010s] (781/808) contextra-store::loom_txn normal_tests::test_pin_current_and_gc_horizon_contract
        PASS [   0.526s] (782/808) contextra-store::proc_fd_exhaustion test_recovery_fd_exhaustion_regression
        FAIL [   9.962s] (783/808) contextra-store::proc_resource_leaks t_replay_rss_1_streaming_replay_bounded
  stdout ───

    running 1 test
    T-REPLAY-RSS-1: WAL 256 MiB, Frames 1024, RSS-Delta 91 MiB
    test t_replay_rss_1_streaming_replay_bounded ... FAILED

    failures:

    failures:
        t_replay_rss_1_streaming_replay_bounded

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 9.92s

  stderr ───

    thread 't_replay_rss_1_streaming_replay_bounded' panicked at crates/contextra-store/tests/proc_resource_leaks.rs:248:5:
    Replay-RSS-Delta 91 MiB ≥ 64 MiB bei 256 MiB WAL
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   7.308s] (784/808) contextra-store::proc_resource_leaks test_file_descriptor_leak_on_repeated_open_close
        PASS [  27.308s] (785/808) contextra-store::proc_resource_leaks test_memory_rss_footprint_under_continuous_load
        PASS [   4.476s] (786/808) contextra-store::scan_alloc borrowing_scan_differenztest_gegen_scan_range
        PASS [   0.254s] (787/808) contextra-store::scan_alloc scan_10k_ohne_allokation
        PASS [   0.307s] (788/808) contextra-store::scan_alloc seek_springt_und_liefert_reihenfolge
        PASS [   0.032s] (789/808) contextra-store::stress campaign_stress_store::test_campaign_cancel_safety_intent_locks
        PASS [   1.046s] (790/808) contextra-store::stress campaign_stress_store::test_campaign_commit_rollback_flush_interleaving_32_tasks
        PASS [   0.253s] (791/808) contextra-store::stress campaign_stress_store::test_campaign_group_commit_stress_200_tasks
        PASS [   3.100s] (792/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_bloomfilter_bitflip
        PASS [   3.419s] (793/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_datablock_bitflip
        PASS [   3.142s] (794/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_index_bitflip
        PASS [   3.169s] (795/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_trailer_bitflip
        PASS [   0.835s] (796/808) contextra-store::stress chaos_memory_pressure::test_chaos_memory_pressure_sequential_and_concurrent
        PASS [   1.860s] (797/808) contextra-store::stress chaos_power_cut::test_chaos_power_cut_sigkill_recovery
        PASS [   0.293s] (798/808) contextra-store::stress chaos_task_massacre::test_chaos_task_massacre
        PASS [  15.230s] (799/808) contextra-store::stress wal_recovery_runtime_stall::test_wal_recovery_linear_throughput_no_runtime_stall
        PASS [   0.010s] (800/808) contextra-store::sync_facade mutex_serialisiert_zwei_schreiber
        PASS [   0.009s] (801/808) contextra-store::sync_facade rwlock_liest_geschriebenen_wert
        PASS [   0.010s] (802/808) contextra-store::sync_facade try_lock_scheitert_bei_gehaltenem_guard
        PASS [   0.010s] (803/808) contextra-store::txn campaign_cov_tx_buffer_reap::test_tx_buffer_reap_orphans_bounded_exact_capping_and_time_injection
        PASS [   0.010s] (804/808) contextra-store::txn tx_buffer_byte_budget::tx_buffer_byte_budget_exceeded
        PASS [   0.010s] (805/808) contextra-store::txn tx_buffer_byte_budget::tx_buffer_byte_budget_freed_on_drain_discard_reap
        PASS [   0.010s] (806/808) contextra-store::txn tx_buffer_kv::budget_rejection_leaves_no_key_tracking
        PASS [   0.048s] (807/808) contextra-store::txn tx_buffer_kv::no_budget_or_key_drift
        PASS [   0.010s] (808/808) contextra-store::txn tx_buffer_kv::reap_removes_key_tracking
────────────
     Summary [ 817.095s] 808 tests run: 802 passed (1 slow), 6 failed, 14 skipped
        FAIL [   1.741s] (383/808) contextra-store::core crash_recovery::crash_open_10k_frames_unter_500ms
        FAIL [   0.409s] (449/808) contextra-store::core erasure_crash_phases::crash_after_purge_before_seal_resumes_erase
        FAIL [   0.045s] (575/808) contextra-store::core open_preflight_race::veraltete_vorpruefung_ueberspringt_keine_open_inventur
        FAIL [   0.486s] (719/808) contextra-store::core wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes
        FAIL [   0.150s] (739/808) contextra-store::core wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error
        FAIL [   9.962s] (783/808) contextra-store::proc_resource_leaks t_replay_rss_1_streaming_replay_bounded
error: test run failed
```

## `stress__store__t2n_6` - FAIL

808 Tests (t2n#6), 6 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.014s] (676/808) contextra-store::core tmpfs_klasse::tmpfs_mit_optin_laesst_sich_oeffnen
        PASS [   0.012s] (677/808) contextra-store::core tmpfs_klasse::tmpfs_wird_ohne_optin_abgelehnt
        PASS [   0.091s] (678/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_atomicity
        PASS [   0.135s] (679/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_atomicity_under_contention
        PASS [   0.012s] (680/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_default_trait_removed
        PASS [   0.155s] (681/808) contextra-store::core toctou_put_if_absent::proof_put_if_absent_sees_uncommitted_staged_write
        PASS [   0.011s] (682/808) contextra-store::core toctou_put_if_absent::proof_trait_default_removed
        PASS [   0.157s] (683/808) contextra-store::core tombstone_scan::test_scan_prefix_all_deleted_returns_empty
        PASS [   0.145s] (684/808) contextra-store::core tombstone_scan::test_scan_prefix_excludes_tombstones
        PASS [   0.482s] (685/808) contextra-store::core tombstone_scan::test_scan_prefix_excludes_tombstones_after_flush
        PASS [   0.764s] (686/808) contextra-store::core v0_red_store::restart_without_rebuild
        PASS [   0.348s] (687/808) contextra-store::core v0_red_store::t_13_restart_equivalence_after_abrupt_drop
        PASS [   0.011s] (688/808) contextra-store::core v0_red_store::t_scan_1_blind_scanner_must_not_mint_valid_witness
        PASS [   0.013s] (689/808) contextra-store::core vfs_sstable_recovery_lifecycle::test_fault_vfs_rename_failure_cleans_up_tmp
        PASS [   0.014s] (690/808) contextra-store::core vfs_sstable_recovery_lifecycle::test_sstable_lifecycle_on_vfs
        PASS [   0.072s] (691/808) contextra-store::core vfs_write_private::ersetzen_haelt_0600_und_hinterlaesst_keine_temp_datei
        PASS [   0.033s] (692/808) contextra-store::core vfs_write_private::private_datei_hat_modus_0600_und_inhalt
        PASS [  27.759s] (693/808) contextra-store::core tenant_scoped_storage::scan_prefix_never_crosses_tenant_boundary
        PASS [   0.099s] (694/808) contextra-store::core wal_crash_tail::b08_genulltes_neuestes_segment_jeder_laenge_oeffnet
        PASS [   0.038s] (695/808) contextra-store::core wal_crash_tail::b08_nicht_null_bytes_ohne_header_bleiben_fail_closed
        PASS [  16.827s] (696/808) contextra-store::core wal_crash_tail::b08_crashpunkte_verlieren_nie_bestaetigte_commits
        PASS [   0.031s] (697/808) contextra-store::core wal_crash_tail::enospc_beim_anhang_im_vorgefuellten_bereich
        PASS [   0.042s] (698/808) contextra-store::core wal_crash_tail::enospc_beim_wachstum_des_segments
        PASS [   0.225s] (699/808) contextra-store::core wal_header_lost::zeroed_wal_header_with_frames_stays_fail_closed
        PASS [   1.146s] (700/808) contextra-store::core wal_crash_tail::b526_buffered_rotation_macht_das_abgeloeste_segment_dauerhaft
        PASS [   0.568s] (701/808) contextra-store::core wal_mfw5_v0_red::v0_red_mfw5_ambiguous_tail_quarantines_instead_of_silent_drop
        PASS [   0.182s] (702/808) contextra-store::core wal_mfw5_v0_red::v0_red_mfw5_ambiguous_tail_under_fail_policy_errors
        PASS [   0.119s] (703/808) contextra-store::core wal_mfw5_v0_red::v0_red_mfw5_new_store_writes_mfw5_header
        PASS [   0.114s] (704/808) contextra-store::core wal_repair::repair_wal_lehnt_offene_instanz_mit_already_locked_ab
        PASS [   0.202s] (705/808) contextra-store::core wal_repair::repair_wal_kuerzt_abgerissenen_tail_nach_close_und_liefert_open_report
        PASS [   0.023s] (706/808) contextra-store::core wal_reserve::ohne_platz_fuer_reserve_oeffnet_der_store_read_only
        PASS [   0.050s] (707/808) contextra-store::core wal_reserve::reserve_entsteht_neu_und_writes_laufen_weiter
        PASS [   0.036s] (708/808) contextra-store::core wal_sync_wahl::wal_sync_waehlt_nach_dateiwachstum
        PASS [   0.110s] (709/808) contextra-store::core wal_reserve::wal_enospc_mit_reserve_wird_read_only_statt_poisoned
        PASS [   0.123s] (710/808) contextra-store::core wal_systematic_crash::crash_exactly_at_fsync_after_commit_marker
        PASS [  68.815s] (711/808) contextra-store::core model_based_mvcc_flush::prop_model_based_mvcc_flush_simulation
        PASS [   1.991s] (712/808) contextra-store::core wal_systematic_crash::systematic_crash_at_every_wal_io_point
        PASS [  84.697s] (713/808) contextra-store::core sstable_audit::test_sstable_truncation_all_byte_positions
        PASS [   0.339s] (714/808) contextra-store::core wal_truncate_ordering::proof_concurrent_flush_and_truncate_no_panic
        PASS [   1.175s] (715/808) contextra-store::core wps_erase_segments::erase_document_purges_vector_and_text_segments
        PASS [   1.221s] (716/808) contextra-store::core wps_erase_segments::seg_crash_between_manifest_and_unlink_resumes
        PASS [   1.258s] (717/808) contextra-store::core wps_erase_segments::purge_flush_crash_after_manifest_before_sync_dir
        PASS [   1.321s] (718/808) contextra-store::core wps_erase_segments::purge_flush_crash_after_segments_before_manifest
        PASS [   0.701s] (719/808) contextra-store::core wps_erase_segments::seg_lease_blocks_unlink_until_released
        FAIL [   1.014s] (720/808) contextra-store::core wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes
  stdout ───

    running 1 test
    test wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes ... FAILED

    failures:

    failures:
        wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 420 filtered out; finished in 1.00s

  stderr ───

    thread 'wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes' panicked at crates/contextra-store/tests/core/wps_erase_segments.rs:578:50:
    called `Result::unwrap()` on an `Err` value: Busy { active: 2 }
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.977s] (721/808) contextra-store::core wps_erase_segments::seg_crash_between_unlink_and_sync_dir_resumes
        PASS [   1.039s] (722/808) contextra-store::core wps_erase_segments::seg_rewrite_bundles_jobs_with_started_purge
        PASS [   0.462s] (723/808) contextra-store::core wps_erase_segments::t_seg_5_restricted_job_keeps_view_after_crash
        PASS [   0.887s] (724/808) contextra-store::core wps_erase_segments::seg_rewrite_enospc_is_pending_never_sealed
        PASS [   0.540s] (725/808) contextra-store::core wps_flush_delta::crash_flush_after_manifest_before_sync_dir
        PASS [   0.780s] (726/808) contextra-store::core wps_flush_delta::crash_flush_after_segments_before_manifest
        PASS [   1.361s] (727/808) contextra-store::core wps_erase_segments::t_seg_4_restore_after_erase_equals_replay
        PASS [   0.857s] (728/808) contextra-store::core wps_segment_lifecycle::t_apply_3_replay_over_budget_flushes_or_errors
        PASS [   1.020s] (729/808) contextra-store::core wps_segment_lifecycle::t_enc_1_encrypted_store_segments_contain_no_plaintext_terms
        PASS [   0.336s] (730/808) contextra-store::core wps_segment_lifecycle::t_gate_1_gated_slot_has_no_payload_in_segment
        PASS [   0.138s] (731/808) contextra-store::core wps_segment_lifecycle::t_inv_1_data_dir_inventory_cleans_orphan_derived_files
        PASS [   0.230s] (732/808) contextra-store::core wps_segment_lifecycle::t_inv_1_open_removes_wal_segments_below_checkpoint
        PASS [   0.060s] (733/808) contextra-store::core wps_segment_lifecycle::t_inv_1_open_reports_quarantine_files
        PASS [   0.386s] (734/808) contextra-store::core wps_segment_lifecycle::t_seg_1_reopen_restores_views_from_segments
        PASS [   0.437s] (735/808) contextra-store::core wps_segment_lifecycle::t_seg_2_no_double_apply_after_restore
        PASS [   3.074s] (736/808) contextra-store::core wps_flush_delta::t_flush_1_flush_cost_scales_with_delta
        FAIL [   0.366s] (737/808) contextra-store::core wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error
  stdout ───

    running 1 test
    test wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error ... FAILED

    failures:

    failures:
        wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 420 filtered out; finished in 0.36s

  stderr ───

    thread 'wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error' panicked at crates/contextra-store/tests/core/wps_segment_lifecycle.rs:602:5:
    T-SEG-3: erwartet SegmentCorrupt, erhalten None
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.374s] (738/808) contextra-store::core wps_wal_hot_path::t_wal_1_one_fsync_per_batch_one_open_per_segment
        PASS [   0.067s] (739/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_prefix_bound_overflow
        PASS [   0.063s] (740/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_scan_ordering_inversion
        PASS [   0.044s] (741/808) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_uncommitted_rollback_leakage
        PASS [   2.402s] (742/808) contextra-store::core wps_segment_lifecycle::t_gc_1_data_dir_bounded_after_n_flushes
        PASS [   0.242s] (743/808) contextra-store::differential proptest_model_based::test_failing_proptest_sequence
        PASS [   8.981s] (744/808) contextra-store::core wps_flush_delta::t_flush_2_chain_merge_keeps_chain_le_8
        PASS [   4.866s] (745/808) contextra-store::differential redb_operation_sequence::differential_redb_concurrent_compaction_under_load
        PASS [  14.971s] (746/808) contextra-store::differential redb_operation_sequence::differential_redb_under_memory_pressure_large_values
        PASS [   1.178s] (747/808) contextra-store::differential redb_operation_sequence::ops_debug_output_is_bounded
        PASS [   0.019s] (748/808) contextra-store::fault b514_manifest_poison::b514_manifest_partial_write_poisons_manifest_and_health
        PASS [   0.014s] (749/808) contextra-store::fault b55c_hardening::b55c_recovery_cleanup_syncs_dir_and_counts_failure
        PASS [   0.013s] (750/808) contextra-store::fault b55c_hardening::b55c_sstable_finish_wraps_post_rename_sync_dir_as_replaced_sync_open
        PASS [   0.022s] (751/808) contextra-store::fault b55c_hardening::recovery_stale_wal_sync_dir_fehler_zaehlt_in_open_report
        PASS [   0.096s] (752/808) contextra-store::fault commit_core_batch_rollback::test_batch_rollback_does_not_truncate_valid_history
        PASS [   0.017s] (753/808) contextra-store::fault create_collection_atomic::create_collection_validates_binding_fields
        PASS [   2.349s] (754/808) contextra-store::fault create_collection_atomic::p6_ingest_create_collection_matrix_positive_control
        PASS [   2.282s] (755/808) contextra-store::fault create_collection_atomic::p6_ingest_create_collection_prefix_matrix
        PASS [   0.075s] (756/808) contextra-store::fault disk_full_during_write::test_disk_full_during_embedding_write_leaves_no_phantom_state
        PASS [   0.049s] (757/808) contextra-store::fault durability_outcome_typed::failed_fsync_reports_unknown_then_poisoned_and_close_fails_closed
        PASS [   0.069s] (758/808) contextra-store::fault durability_outcome_typed::second_open_is_a_typed_lock_error
        PASS [   0.325s] (759/808) contextra-store::fault gen_cutover::cutover_moves_referenced_records_and_survives_reopen
        PASS [   0.197s] (760/808) contextra-store::fault gen_cutover::failed_cutover_frame_leaves_old_generation_and_removes_stage
        PASS [   0.123s] (761/808) contextra-store::fault gen_cutover::stale_cutover_is_rejected
        PASS [   0.219s] (762/808) contextra-store::fault group_commit_actor::durable_group_reports_committed_when_next_fails
        PASS [   0.218s] (763/808) contextra-store::fault group_commit_actor::failed_group_append_outcomes_agree_with_restart
        PASS [   0.237s] (764/808) contextra-store::fault group_commit_actor::parallel_commits_all_durable_after_reopen
        PASS [   0.666s] (765/808) contextra-store::fault group_commit_actor::torn_write_tail_is_cut_and_never_acked
        PASS [   0.011s] (766/808) contextra-store::fault replaced_sync_open::copy_durable_fehler_vor_rename_ist_nicht_ersetzt
        PASS [   0.011s] (767/808) contextra-store::fault replaced_sync_open::copy_durable_sync_dir_fehler_ist_ersetzt_sync_offen
        PASS [   0.073s] (768/808) contextra-store::fault st_befunde_fault::st06_poison_blocks_flush
        PASS [   0.433s] (769/808) contextra-store::fault t_apply_1_replay_over_budget::v0_red_t_apply_1_replay_over_budget_must_not_silently_exceed_ram_limit
        PASS [   0.222s] (770/808) contextra-store::fault t_out_1_flusher_drop::v0_red_t_out_1_flusher_drop_after_sync_reports_outcome_unknown
        PASS [   0.012s] (771/808) contextra-store::fault v3_actor_faults::d92_rejects_legacy_store_without_touching_directory
        PASS [   0.078s] (772/808) contextra-store::fault v3_actor_faults::f14_enospc_on_flush_enters_read_only_degraded_while_reads_and_erase_work
        PASS [   0.241s] (773/808) contextra-store::fault v3_actor_faults::i12_wal_checkpoint_truncation_detected_fail_stop
        PASS [   0.084s] (774/808) contextra-store::fault v3_actor_faults::t_apply_2_invariant_violation_fails_open_with_wal_apply_failed
        PASS [   0.210s] (775/808) contextra-store::fault v3_actor_faults::v4_fused_flush_persists_time_index_for_restart_without_wal_replay
        PASS [   0.239s] (776/808) contextra-store::fault wal_write_failure_recovery::wal_write_failure_poisons_and_reopen_recovers
        PASS [   0.017s] (777/808) contextra-store::loom_txn normal_tests::test_concurrent_snapshot_registry_stress
        PASS [   0.010s] (778/808) contextra-store::loom_txn normal_tests::test_pin_current_and_gc_horizon_contract
        PASS [   1.160s] (779/808) contextra-store::proc_fd_exhaustion test_recovery_fd_exhaustion_regression
        PASS [  45.798s] (780/808) contextra-store::differential redb_operation_sequence::differential_lsm_vs_redb
        PASS [  48.416s] (781/808) contextra-store::differential campaign_prop_lsm_ops::prop_campaign_lsm_differential_simulation
        PASS [  69.638s] (782/808) contextra-store::differential proptest_model_based::prop_model_based_lsm_simulation
        FAIL [  11.001s] (783/808) contextra-store::proc_resource_leaks t_replay_rss_1_streaming_replay_bounded
  stdout ───

    running 1 test
    T-REPLAY-RSS-1: WAL 256 MiB, Frames 1024, RSS-Delta 91 MiB
    test t_replay_rss_1_streaming_replay_bounded ... FAILED

    failures:

    failures:
        t_replay_rss_1_streaming_replay_bounded

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 10.95s

  stderr ───

    thread 't_replay_rss_1_streaming_replay_bounded' panicked at crates/contextra-store/tests/proc_resource_leaks.rs:248:5:
    Replay-RSS-Delta 91 MiB ≥ 64 MiB bei 256 MiB WAL
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.669s] (784/808) contextra-store::scan_alloc scan_10k_ohne_allokation
        PASS [   0.362s] (785/808) contextra-store::scan_alloc seek_springt_und_liefert_reihenfolge
        PASS [   0.054s] (786/808) contextra-store::stress campaign_stress_store::test_campaign_cancel_safety_intent_locks
        PASS [   2.069s] (787/808) contextra-store::stress campaign_stress_store::test_campaign_commit_rollback_flush_interleaving_32_tasks
        PASS [   0.445s] (788/808) contextra-store::stress campaign_stress_store::test_campaign_group_commit_stress_200_tasks
        PASS [  10.230s] (789/808) contextra-store::scan_alloc borrowing_scan_differenztest_gegen_scan_range
        PASS [   7.705s] (790/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_bloomfilter_bitflip
        PASS [   7.684s] (791/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_index_bitflip
        PASS [   8.926s] (792/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_datablock_bitflip
        PASS [   1.837s] (793/808) contextra-store::stress chaos_memory_pressure::test_chaos_memory_pressure_sequential_and_concurrent
        PASS [   3.137s] (794/808) contextra-store::stress chaos_power_cut::test_chaos_power_cut_sigkill_recovery
        PASS [   0.583s] (795/808) contextra-store::stress chaos_task_massacre::test_chaos_task_massacre
        PASS [   7.603s] (796/808) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_trailer_bitflip
        PASS [  27.079s] (797/808) contextra-store::proc_resource_leaks test_file_descriptor_leak_on_repeated_open_close
        PASS [  41.068s] (798/808) contextra-store::proc_resource_leaks test_memory_rss_footprint_under_continuous_load
        PASS [  15.191s] (799/808) contextra-store::stress wal_recovery_runtime_stall::test_wal_recovery_linear_throughput_no_runtime_stall
        PASS [   0.011s] (800/808) contextra-store::sync_facade rwlock_liest_geschriebenen_wert
        PASS [   0.011s] (801/808) contextra-store::sync_facade try_lock_scheitert_bei_gehaltenem_guard
        PASS [   0.011s] (802/808) contextra-store::sync_facade mutex_serialisiert_zwei_schreiber
        PASS [   0.011s] (803/808) contextra-store::txn campaign_cov_tx_buffer_reap::test_tx_buffer_reap_orphans_bounded_exact_capping_and_time_injection
        PASS [   0.010s] (804/808) contextra-store::txn tx_buffer_byte_budget::tx_buffer_byte_budget_freed_on_drain_discard_reap
        PASS [   0.010s] (805/808) contextra-store::txn tx_buffer_byte_budget::tx_buffer_byte_budget_exceeded
        PASS [   0.010s] (806/808) contextra-store::txn tx_buffer_kv::budget_rejection_leaves_no_key_tracking
        PASS [   0.010s] (807/808) contextra-store::txn tx_buffer_kv::reap_removes_key_tracking
        PASS [   0.050s] (808/808) contextra-store::txn tx_buffer_kv::no_budget_or_key_drift
────────────
     Summary [ 422.021s] 808 tests run: 802 passed (1 slow), 6 failed, 14 skipped
        FAIL [   1.859s] (382/808) contextra-store::core crash_recovery::crash_open_10k_frames_unter_500ms
        FAIL [   0.865s] (447/808) contextra-store::core erasure_crash_phases::crash_after_purge_before_seal_resumes_erase
        FAIL [   0.079s] (572/808) contextra-store::core open_preflight_race::veraltete_vorpruefung_ueberspringt_keine_open_inventur
        FAIL [   1.014s] (720/808) contextra-store::core wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes
        FAIL [   0.366s] (737/808) contextra-store::core wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error
        FAIL [  11.001s] (783/808) contextra-store::proc_resource_leaks t_replay_rss_1_streaming_replay_bounded
error: test run failed
```

## `stress_build__engine` - FAIL

Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the features: `test-utils` | FEATURE-DEFEKT: Ziel braucht Features `test-utils`

```
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted

# FEATURE_BUILD_FAIL: Fallback auf Default-Features fuer Stresslauf

$ cargo test --release -p contextra-engine --locked --no-fail-fast --no-run --lib --test relations --test integration --test document_lifecycle --test v3e_red --test catalog --test en_regressions --test commit_crash --test commit_semantics --test erase --test erase_residue --test install_key_open --test filter_metadata_eval --test open_report --test erase_generations --test key_provider --test loom_vis_table --test loom_cutover_snapshot --test relation_erasure_conformance --test upsert_erase_100_rounds --test upsert_batch --test pending_delete_worker
error: target `v3e_red` in package `contextra-engine` requires the features: `test-utils`
Consider enabling them by passing, e.g., `--features="test-utils"`
```

## `stress_build__vector` - FAIL

Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```
error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
```

## `stress__text__par_1` - FAIL

288 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 2 Waermepause(n): Zeitgrenzen in Tests nicht wertbar

```
        PASS [   0.014s] (130/288) contextra-text::integration analyzer_golden::kennung_bleibt_als_ganzes_token
        PASS [   0.238s] (131/288) contextra-text tokenizer::tests::test_german_tokenizer_never_panics
        PASS [   0.211s] (132/288) contextra-text tokenizer::tests::test_tokenizer_never_panics
        PASS [   0.019s] (133/288) contextra-text::integration analyzer_golden::kennungen_bleiben_ganz_und_in_teilen
        PASS [   0.021s] (134/288) contextra-text::integration analyzer_golden::komposita_golden_liste_und_abweichungen
        PASS [   0.019s] (135/288) contextra-text::integration analyzer_golden::komposita_haben_inkrement_null
        PASS [   0.019s] (136/288) contextra-text::integration analyzer_golden::kurze_teile_werden_nicht_indiziert
        PASS [   0.019s] (137/288) contextra-text::integration analyzer_golden::nur_die_gefaltete_form_wird_emittiert
        PASS [   0.088s] (138/288) contextra-text::integration analyzer_golden::geschuetzte_fachbegriffe_ueberleben_den_stoppwortfilter
        PASS [   0.021s] (139/288) contextra-text::integration analyzer_golden::paragraphenangabe_ganz_und_in_teilen
        PASS [   0.020s] (140/288) contextra-text::integration analyzer_golden::pflichtbegriffe_teilen_einen_term_mit_dem_dokument
        PASS [   0.018s] (141/288) contextra-text::integration analyzer_golden::segmentgrenze_wird_in_splitter_limit_hits_gezaehlt
        PASS [   0.021s] (142/288) contextra-text::integration analyzer_golden::sprache_waehlt_die_stoppwortliste
        PASS [   0.019s] (143/288) contextra-text::integration analyzer_golden::tail_entfernen_und_umschluesseln
        PASS [   0.018s] (144/288) contextra-text::integration analyzer_golden::ueberlanges_wort_bleibt_ungeteilt_und_wird_gezaehlt
        PASS [   0.018s] (145/288) contextra-text::integration analyzer_golden::zerlegte_umlaute_werden_wie_zusammengesetzte_gefaltet
        PASS [   0.021s] (146/288) contextra-text::integration analyzer_golden::zu_grosse_eingabe_wird_abgewiesen_statt_abgeschnitten
        PASS [   0.022s] (147/288) contextra-text::integration audit_inspection::inspect_20_compounds
        PASS [   0.020s] (148/288) contextra-text::integration audit_inspection::inspect_umlaut_bimap
        PASS [   0.029s] (149/288) contextra-text::integration audit_inspection::test_b3_avgdl_consistency_100_insert_50_delete
        PASS [   0.018s] (150/288) contextra-text::integration audit_inspection::test_b6_morphology_idempotency_and_proper_nouns
        PASS [   0.029s] (151/288) contextra-text::integration bm25_candidate_stream::test_stream_batching_and_exact_sizes
        PASS [   0.022s] (152/288) contextra-text::integration bm25_candidate_stream::test_stream_deduplication_across_reloads
        PASS [   0.055s] (153/288) contextra-text::integration audit_inspection::test_b5_wand_vs_bruteforce_1000_docs_3_terms
        PASS [   0.019s] (154/288) contextra-text::integration bm25_candidate_stream::test_stream_empty_query_and_no_hits
        PASS [   0.032s] (155/288) contextra-text::integration bm25_candidate_stream::test_stream_laziness_measurement
        PASS [   0.019s] (156/288) contextra-text::integration bm25_candidate_stream::test_stream_snapshot_isolation
        PASS [   0.029s] (157/288) contextra-text::integration bm25_candidate_stream::test_stream_matches_full_search_ordering
        PASS [   0.016s] (158/288) contextra-text::integration bm25_edge_cases::test_bm25_avg_doc_len_zero
        PASS [   0.015s] (159/288) contextra-text::integration bm25_edge_cases::test_bm25_b_one
        PASS [   0.017s] (160/288) contextra-text::integration bm25_edge_cases::test_bm25_b_zero
        PASS [   0.016s] (161/288) contextra-text::integration bm25_edge_cases::test_bm25_df_greater_than_n
        PASS [   0.015s] (162/288) contextra-text::integration bm25_edge_cases::test_bm25_df_zero
        PASS [   0.015s] (163/288) contextra-text::integration bm25_edge_cases::test_bm25_doc_len_zero
        PASS [   0.015s] (164/288) contextra-text::integration bm25_edge_cases::test_bm25_n_zero
        PASS [   0.016s] (165/288) contextra-text::integration bm25_edge_cases::test_bm25_k1_zero
        PASS [   0.015s] (166/288) contextra-text::integration bm25_edge_cases::test_bm25_tf_u32_max
        PASS [   0.015s] (167/288) contextra-text::integration bm25_edge_cases::test_bm25_tf_zero
        PASS [   0.016s] (168/288) contextra-text::integration bm25_reference_values::test_bm25_known_reference_value
        PASS [   0.015s] (169/288) contextra-text::integration bm25_reference_values::test_bm25_reference_table
        PASS [   0.015s] (170/288) contextra-text::integration bm25f_field_weighting::test_bm25f_degeneration_exact_match_single_field
        PASS [   0.016s] (171/288) contextra-text::integration bm25_reference_values::test_bm25f_reference_value
        PASS [   0.014s] (172/288) contextra-text::integration bm25f_field_weighting::test_bm25f_struct_integration
        PASS [   0.015s] (173/288) contextra-text::integration bm25f_field_weighting::test_bm25f_title_body_context_prefix_weighting
        PASS [   0.016s] (174/288) contextra-text::integration bm25f_field_weighting::test_bm25f_zero_panic_extreme_inputs
        PASS [   0.015s] (175/288) contextra-text::integration bm25f_field_weighting::test_bm25f_zero_weights_or_frequencies_return_zero
        PASS [   0.019s] (176/288) contextra-text::integration concurrent_metadata::test_concurrent_upserts_no_panic
        PASS [   0.017s] (177/288) contextra-text::integration concurrent_metadata::test_concurrent_upserts_stats_eventual_count
        PASS [   0.019s] (178/288) contextra-text::integration concurrent_metadata::test_sequential_large_batch_stats_correct
        PASS [   0.016s] (179/288) contextra-text::integration corrupt_blobs::corrupt_batch_posting_list_fails_search
        PASS [   0.018s] (180/288) contextra-text::integration corrupt_blobs::corrupt_forward_index_fails_delete_without_removing_anything
        PASS [   0.017s] (181/288) contextra-text::integration corrupt_blobs::tombstones_count_in_namespace_containing_zero
        PASS [   0.079s] (182/288) contextra-text::integration domain_compound_integration::test_medical_compounds_decomposition_at_least_20_cases
        PASS [   0.086s] (183/288) contextra-text::integration domain_compound_integration::test_legal_compounds_decomposition_at_least_20_cases
        PASS [   0.083s] (184/288) contextra-text::integration domain_compound_integration::test_protected_terms_are_not_decomposed
        PASS [   0.020s] (185/288) contextra-text::integration domain_vocab_quality::test_compound_splitter_sample_decomp
        PASS [   0.023s] (186/288) contextra-text::integration domain_vocab_quality::test_domain_vocabulary_cold_start_loading_performance
        PASS [   0.023s] (187/288) contextra-text::integration domain_vocab_quality::test_domain_vocabulary_sample_term_recognition
        PASS [   0.020s] (188/288) contextra-text::integration domain_vocab_quality::test_minimum_list_sizes
        PASS [   0.017s] (189/288) contextra-text::integration domain_vocab_quality::test_no_empty_lines_in_raw_data_blocks
        PASS [   0.087s] (190/288) contextra-text::integration domain_vocab_quality::test_compound_splitter_before_after_domain_expansion_comparison
        PASS [   0.039s] (191/288) contextra-text::integration domain_vocab_quality::test_no_duplicates_and_valid_formatting
        PASS [   0.022s] (192/288) contextra-text::integration domain_vocab_quality::test_stems_and_protected_terms_disjoint
        PASS [   0.015s] (193/288) contextra-text::integration fault_injection_limits_test::test_inspect_key_lifecycle
        PASS [   0.016s] (194/288) contextra-text::integration fault_injection_limits_test::test_invalid_utf8_payload_returns_error
        PASS [   0.028s] (195/288) contextra-text::integration domain_vocab_quality::test_umlaut_normalization_consistency
        PASS [   0.030s] (196/288) contextra-text::integration fault_injection_limits_test::test_oversized_payload_returns_capacity_exceeded
        PASS [   0.028s] (197/288) contextra-text::integration fault_injection_limits_test::test_oversized_query_returns_capacity_exceeded
        PASS [   0.031s] (198/288) contextra-text::integration index_purge_proptests::prop_compound_splitter_hyphenated_never_panic
        PASS [   0.023s] (199/288) contextra-text::integration index_purge_proptests::prop_compound_splitter_umlauts_and_sz_never_panic
        PASS [   0.026s] (200/288) contextra-text::integration index_purge_proptests::prop_tokenizer_case_and_normalization_determinism
        PASS [   0.018s] (201/288) contextra-text::integration index_purge_proptests::test_collection_purge_report_and_reloaded_search
        PASS [   0.018s] (202/288) contextra-text::integration index_purge_proptests::test_compile_protected_regex_valid_pattern
        PASS [   0.019s] (203/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_empty_and_short
        PASS [   0.020s] (204/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_exact_128_bytes
        PASS [   0.019s] (205/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_german_umlauts_and_sz
        PASS [   0.021s] (206/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_hyphenated_words
        PASS [   0.021s] (207/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_extend_vocabulary
        PASS [   0.021s] (208/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_language_code
        PASS [   0.020s] (209/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_with_min_length_boundaries
        PASS [   0.019s] (210/288) contextra-text::integration index_purge_proptests::test_index_purge_search_never_returns_purged_doc
        PASS [   0.017s] (211/288) contextra-text::integration index_purge_proptests::test_purge_search_non_retrieval_after_reload
        PASS [   0.020s] (212/288) contextra-text::integration kennung_suche::ganze_kennung_findet_ihr_dokument
        PASS [   0.023s] (213/288) contextra-text::integration index_purge_proptests::test_tokenizer_try_new_and_default
        PASS [   0.019s] (214/288) contextra-text::integration kennung_suche::gewoehnlicher_text_trifft_keine_kennung
        PASS [   0.019s] (215/288) contextra-text::integration kennung_suche::teil_einer_kennung_findet_ihr_dokument
        PASS [   0.017s] (216/288) contextra-text::integration pipeline_analyzer_tests::test_normalization_idempotency_and_special_cases
        PASS [   0.022s] (217/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_index_query_identity_and_fingerprint
        PASS [   0.017s] (218/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_limits_enforcement
        PASS [   0.022s] (219/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_token_offsets_strictly_on_char_boundaries
        PASS [   0.111s] (220/288) contextra-text::integration pipeline_analyzer_tests::prop_normalization_idempotency_arbitrary_utf8
        PASS [   0.023s] (221/288) contextra-text::integration pipeline_identity_regression::test_pipeline_identity_point_search_recall
        PASS [   0.039s] (222/288) contextra-text::integration pipeline_identity_regression::test_snapshot_isolation_same_doc_id_update
        PASS [   0.035s] (223/288) contextra-text::integration pipeline_identity_regression::test_transaction_rollback_cleans_entry
        PASS [   0.016s] (224/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_declared_count_exceeds_buffer
        PASS [   0.015s] (225/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_doc_id_overflow
        PASS [   0.015s] (226/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_non_monotonic_deltas_rejected
        PASS [   0.015s] (227/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_trailing_bytes_rejected

# [THERMAL] Pause bei 87.5 C >= 85.0 C
        PASS [   7.431s] (228/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_truncated_payload
        PASS [   0.010s] (229/288) contextra-text::integration posting_roundtrip_tests::test_posting_single_and_multiblock_roundtrip
        PASS [   0.011s] (230/288) contextra-text::integration posting_roundtrip_tests::test_posting_empty_roundtrip
        PASS [   0.011s] (231/288) contextra-text::integration posting_roundtrip_tests::test_v2_golden_bytes_are_feature_independent
        PASS [   0.021s] (232/288) contextra-text::integration proptest_bm25_invariants::prop_1_bm25_score_strictly_positive_for_present_terms
        PASS [   0.022s] (233/288) contextra-text::integration proptest_bm25_invariants::prop_2_bm25_score_monotone_increasing_in_tf
        FAIL [   0.021s] (234/288) contextra-text::integration proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len
  stdout ───

    running 1 test
    test proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len ... FAILED

    failures:

    failures:
        proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 159 filtered out; finished in 0.00s

  stderr ───
    proptest: FileFailurePersistence::SourceParallel set, but failed to find lib.rs or main.rs
    proptest: FileFailurePersistence::SourceParallel set, but failed to find lib.rs or main.rs
    proptest: Saving this and future failures in <REPO>/crates/contextra-text/tests/proptest_bm25_invariants.proptest-regressions
    proptest: If this test was run on a CI system, you may wish to add the following line to your copy of the file.
    cc 17d0d713ba13a553fc3f10142fe86b263555315a3dac745329bcf31864e8f750

    thread 'proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len' panicked at crates/contextra-text/tests/proptest_bm25_invariants.rs:210:1:
    Test failed: Expected score(doc_len1=13783) > score(doc_len2=13784), got score1=0.7189131, score2=0.7189131 at crates/contextra-text/tests/proptest_bm25_invariants.rs:282.
    minimal failing input: tf = 7843, doc_len1 = 13783, doc_len_delta = 1, avg_doc_len = 5513.65, df = 1, n_delta = 0
    successes: 95
    local rejects: 0
    global rejects: 0

    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.


# [THERMAL] Fortgesetzt bei 76.2 C nach 7 s
        PASS [   0.028s] (235/288) contextra-text::integration proptest_bm25_invariants::prop_4_no_nan_output_for_valid_inputs
        PASS [   7.693s] (236/288) contextra-text::integration pipeline_analyzer_tests::prop_pipeline_arbitrary_utf8_never_panics_and_offsets_valid
        PASS [   0.043s] (237/288) contextra-text::integration proptest_bm25_invariants::prop_5_tombstone_isolation_snapshot_semantics
        PASS [   0.027s] (238/288) contextra-text::integration rca_investigation::test_rca_investigation_full_suite
        PASS [   0.141s] (239/288) contextra-text::integration snapshot_concurrency_test::test_snapshot_concurrent_readers_writers_no_deadlock
        PASS [   0.128s] (240/288) contextra-text::integration tail_search::anfragespeicher_haengt_nicht_an_der_indexgroesse
        PASS [   0.015s] (241/288) contextra-text::integration tail_search::beschaedigte_listen_sind_corrupt
        PASS [   0.015s] (242/288) contextra-text::integration tail_search::bm25_params_default_entspricht_d156
        PASS [   0.019s] (243/288) contextra-text::integration tail_search::gleicher_slot_ist_idempotent_und_konflikte_scheitern
        PASS [   0.022s] (244/288) contextra-text::integration tail_search::freeze_filtert_nach_sicht
        PASS [   0.018s] (245/288) contextra-text::integration tail_search::limits_greifen_ohne_teilzustand
        PASS [   0.020s] (246/288) contextra-text::integration tail_search::k_und_parameter_werden_geprueft
        PASS [   0.018s] (247/288) contextra-text::integration tail_search::prop_from_decoded_fail_closed_und_rundlauf
        PASS [   0.019s] (248/288) contextra-text::integration tail_search::remap_lehnt_doppelte_ziele_und_max_slots_ab
        PASS [   8.500s] (249/288) contextra-text::integration bm25_candidate_stream::test_stream_depth_limit_max_search_k
        PASS [   0.306s] (250/288) contextra-text::integration snapshot_oracle_proptest::prop_memory_index_matches_oracle
        PASS [   0.016s] (251/288) contextra-text::integration tail_search::tail_ist_send_und_sync
        PASS [   0.019s] (252/288) contextra-text::integration tail_search::text_tail_implementiert_sync_text_index
        PASS [   0.016s] (253/288) contextra-text::integration text_erasure_conformance::defaults_bound_term_commits_and_enable_dictionary_fallback
        PASS [   0.015s] (254/288) contextra-text::integration text_erasure_conformance::erasure_layer_has_no_blocking_executor_path
        PASS [   0.183s] (255/288) contextra-text::integration tail_search::segment_plus_tail_gleicht_einem_tail
        PASS [   0.018s] (256/288) contextra-text::integration text_erasure_conformance::text_erasure_cursor_pagination_and_cancel
        PASS [   0.019s] (257/288) contextra-text::integration text_erasure_conformance::text_erasure_on_gate_accumulates_without_overwriting_scanner_scope
        PASS [   0.019s] (258/288) contextra-text::integration text_scanner_purger_tests::test_collection_wide_fast_purge
        PASS [   0.134s] (259/288) contextra-text::integration tail_search::suche_gleicht_dem_flachen_scan
        PASS [   0.019s] (260/288) contextra-text::integration text_scanner_purger_tests::test_concurrency_purge_and_read
        PASS [   0.018s] (261/288) contextra-text::integration text_scanner_purger_tests::test_purge_and_bm25_score_equivalence
        PASS [   0.019s] (262/288) contextra-text::integration text_scanner_purger_tests::test_sabotage_unpurged_residual_detected
        PASS [   0.238s] (263/288) contextra-text::integration tail_search::statistik_stammt_nur_aus_allowed
        PASS [   0.019s] (264/288) contextra-text::integration text_scanner_purger_tests::test_scanner_detects_unpurged_residual
        PASS [   0.018s] (265/288) contextra-text::integration text_scanner_purger_tests::test_scanner_positive_control_execution
        PASS [   0.018s] (266/288) contextra-text::integration text_scanner_purger_tests::test_unique_term_dictionary_purge
        PASS [   0.017s] (267/288) contextra-text::integration text_search_at_wrappers::test_bm25_scorer_search_at_snapshot_isolation
        PASS [   0.023s] (268/288) contextra-text::integration text_search_at_wrappers::test_german_index_compound_term_search_at
        PASS [   0.022s] (269/288) contextra-text::integration text_search_at_wrappers::test_german_index_search_at_snapshot_isolation
        PASS [   0.021s] (270/288) contextra-text::integration text_search_at_wrappers::test_wrappers_search_at_edge_cases
        PASS [   0.018s] (271/288) contextra-text::integration tombstone_read_your_writes::proof_deleted_doc_not_in_search_results
        PASS [   0.019s] (272/288) contextra-text::integration tombstone_read_your_writes::proof_tombstone_snapshot_isolation
        PASS [   0.018s] (273/288) contextra-text::integration tombstone_update::test_bm25_correct_after_tombstone_update
        PASS [   0.020s] (274/288) contextra-text::integration tombstone_update::test_multiple_updates_single_tombstone
        PASS [   0.020s] (275/288) contextra-text::integration tombstone_update::test_tombstone_update_no_eager_delete
        PASS [   0.017s] (276/288) contextra-text::integration wand_differential::test_wand_bytes_deadline_stride_64_and_corrupt_err
        PASS [   0.025s] (277/288) contextra-text::integration wand_differential::test_wand_bytes_differential_multiblock_and_allowed
        PASS [   0.023s] (278/288) contextra-text::integration wand_differential::test_wand_edge_cases_deterministic
        PASS [   0.019s] (279/288) contextra-text::integration wand_tie_break_threshold::test_wand_tie_break_at_threshold_boundary
        PASS [   0.017s] (280/288) contextra-text::integration wand_tie_break_threshold::test_wand_tie_break_heterogeneous_scores_threshold_boundary
        PASS [   0.017s] (281/288) contextra-text::integration write_amplification::test_first_insert_io_count
        PASS [   0.018s] (282/288) contextra-text::integration write_amplification::test_resolve_tombstones_cleanup_count
        PASS [   0.015s] (283/288) contextra-text::integration write_amplification::test_tombstone_update_io_count
        PASS [   9.140s] (284/288) contextra-text tokenizer::tests::test_prop_high_density_multibyte_never_panics
        PASS [   0.106s] (285/288) contextra-text::integration wand_differential::prop_wand_differential_randomized_corpus
        PASS [   9.513s] (286/288) contextra-text inverted::tests::tx_tests::test_staged_stats_limit_exceeded
        PASS [   9.746s] (287/288) contextra-text inverted::tests::search_tests::test_high_frequency_term_resident_matches_cold

# [THERMAL] Pause bei 85.5 C >= 85.0 C

# [THERMAL] Fortgesetzt bei 75.5 C nach 6 s
        PASS [  16.802s] (288/288) contextra-text::integration alloc_profiler::alloc_budget_gate
────────────
     Summary [  17.208s] 288 tests run: 287 passed, 1 failed, 1 skipped
        FAIL [   0.021s] (234/288) contextra-text::integration proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len
error: test run failed
```

## `stress__text__t1_2` - FAIL

288 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.011s] (118/288) contextra-text tokenizer::tests::test_tokenizer_filters_stopwords
        PASS [   0.011s] (119/288) contextra-text tokenizer::tests::test_tokenizer_handles_unicode
        PASS [   0.014s] (120/288) contextra-text tokenizer::tests::test_tokenizer_multibyte_slicing_boundaries
        PASS [   0.135s] (121/288) contextra-text tokenizer::tests::test_tokenizer_never_panics
        PASS [   0.015s] (122/288) contextra-text tokenizer::tests::test_tokenizers_panic_free_edge_cases
        PASS [   0.014s] (123/288) contextra-text tokenizer::tests::test_trie_caching_performance_bug_txt_002
        PASS [   0.014s] (124/288) contextra-text tokenizer::tests::test_try_new_constructors_succeed
        PASS [   0.014s] (125/288) contextra-text tokenizer::tests::test_umlaut_url_und_utf8_truncate_ohne_panic
        PASS [   0.014s] (126/288) contextra-text tokenizer::tests::test_url_email_protection_bug_txt_001
        PASS [   0.062s] (127/288) contextra-text wand::tests::test_block_max_wand_equivalence_and_pruning_performance
        PASS [   0.011s] (128/288) contextra-text wire::tests::beschaedigte_daten_sind_fehler
        PASS [   0.010s] (129/288) contextra-text wire::tests::golden_bytes_bleiben_lesbar_und_stabil
        PASS [   2.300s] (130/288) contextra-text::integration alloc_profiler::alloc_budget_gate
        PASS [   0.056s] (131/288) contextra-text::integration analyzer_golden::analyse_ist_stabil
        PASS [   0.013s] (132/288) contextra-text::integration analyzer_golden::anfrage_ist_dedupliziert_und_nach_bytes_sortiert
        PASS [   0.011s] (133/288) contextra-text::integration analyzer_golden::fingerprint_ist_festgehalten
        PASS [   0.012s] (134/288) contextra-text::integration analyzer_golden::fingerprint_reagiert_auf_jeden_eingang
        PASS [   0.052s] (135/288) contextra-text::integration analyzer_golden::geschuetzte_fachbegriffe_ueberleben_den_stoppwortfilter
        PASS [   0.013s] (136/288) contextra-text::integration analyzer_golden::gewoehnliche_woerter_sind_keine_kennung
        PASS [   0.011s] (137/288) contextra-text::integration analyzer_golden::kennung_bleibt_als_ganzes_token
        PASS [   0.013s] (138/288) contextra-text::integration analyzer_golden::kennungen_bleiben_ganz_und_in_teilen
        PASS [   0.014s] (139/288) contextra-text::integration analyzer_golden::komposita_golden_liste_und_abweichungen
        PASS [   0.013s] (140/288) contextra-text::integration analyzer_golden::komposita_haben_inkrement_null
        PASS [   0.013s] (141/288) contextra-text::integration analyzer_golden::kurze_teile_werden_nicht_indiziert
        PASS [   0.013s] (142/288) contextra-text::integration analyzer_golden::nur_die_gefaltete_form_wird_emittiert
        PASS [   0.013s] (143/288) contextra-text::integration analyzer_golden::paragraphenangabe_ganz_und_in_teilen
        PASS [   0.013s] (144/288) contextra-text::integration analyzer_golden::pflichtbegriffe_teilen_einen_term_mit_dem_dokument
        PASS [   0.013s] (145/288) contextra-text::integration analyzer_golden::segmentgrenze_wird_in_splitter_limit_hits_gezaehlt
        PASS [   0.013s] (146/288) contextra-text::integration analyzer_golden::sprache_waehlt_die_stoppwortliste
        PASS [   0.013s] (147/288) contextra-text::integration analyzer_golden::tail_entfernen_und_umschluesseln
        PASS [   0.012s] (148/288) contextra-text::integration analyzer_golden::ueberlanges_wort_bleibt_ungeteilt_und_wird_gezaehlt
        PASS [   0.013s] (149/288) contextra-text::integration analyzer_golden::zerlegte_umlaute_werden_wie_zusammengesetzte_gefaltet
        PASS [   0.013s] (150/288) contextra-text::integration analyzer_golden::zu_grosse_eingabe_wird_abgewiesen_statt_abgeschnitten
        PASS [   0.014s] (151/288) contextra-text::integration audit_inspection::inspect_20_compounds
        PASS [   0.014s] (152/288) contextra-text::integration audit_inspection::inspect_umlaut_bimap
        PASS [   0.021s] (153/288) contextra-text::integration audit_inspection::test_b3_avgdl_consistency_100_insert_50_delete
        PASS [   0.032s] (154/288) contextra-text::integration audit_inspection::test_b5_wand_vs_bruteforce_1000_docs_3_terms
        PASS [   0.013s] (155/288) contextra-text::integration audit_inspection::test_b6_morphology_idempotency_and_proper_nouns
        PASS [   0.020s] (156/288) contextra-text::integration bm25_candidate_stream::test_stream_batching_and_exact_sizes
        PASS [   0.015s] (157/288) contextra-text::integration bm25_candidate_stream::test_stream_deduplication_across_reloads
        PASS [   0.451s] (158/288) contextra-text::integration bm25_candidate_stream::test_stream_depth_limit_max_search_k
        PASS [   0.012s] (159/288) contextra-text::integration bm25_candidate_stream::test_stream_empty_query_and_no_hits
        PASS [   0.022s] (160/288) contextra-text::integration bm25_candidate_stream::test_stream_laziness_measurement
        PASS [   0.020s] (161/288) contextra-text::integration bm25_candidate_stream::test_stream_matches_full_search_ordering
        PASS [   0.015s] (162/288) contextra-text::integration bm25_candidate_stream::test_stream_snapshot_isolation
        PASS [   0.011s] (163/288) contextra-text::integration bm25_edge_cases::test_bm25_avg_doc_len_zero
        PASS [   0.011s] (164/288) contextra-text::integration bm25_edge_cases::test_bm25_b_one
        PASS [   0.010s] (165/288) contextra-text::integration bm25_edge_cases::test_bm25_b_zero
        PASS [   0.010s] (166/288) contextra-text::integration bm25_edge_cases::test_bm25_df_greater_than_n
        PASS [   0.010s] (167/288) contextra-text::integration bm25_edge_cases::test_bm25_df_zero
        PASS [   0.010s] (168/288) contextra-text::integration bm25_edge_cases::test_bm25_doc_len_zero
        PASS [   0.010s] (169/288) contextra-text::integration bm25_edge_cases::test_bm25_k1_zero
        PASS [   0.010s] (170/288) contextra-text::integration bm25_edge_cases::test_bm25_n_zero
        PASS [   0.010s] (171/288) contextra-text::integration bm25_edge_cases::test_bm25_tf_u32_max
        PASS [   0.010s] (172/288) contextra-text::integration bm25_edge_cases::test_bm25_tf_zero
        PASS [   0.010s] (173/288) contextra-text::integration bm25_reference_values::test_bm25_known_reference_value
        PASS [   0.010s] (174/288) contextra-text::integration bm25_reference_values::test_bm25_reference_table
        PASS [   0.010s] (175/288) contextra-text::integration bm25_reference_values::test_bm25f_reference_value
        PASS [   0.011s] (176/288) contextra-text::integration bm25f_field_weighting::test_bm25f_degeneration_exact_match_single_field
        PASS [   0.010s] (177/288) contextra-text::integration bm25f_field_weighting::test_bm25f_struct_integration
        PASS [   0.011s] (178/288) contextra-text::integration bm25f_field_weighting::test_bm25f_title_body_context_prefix_weighting
        PASS [   0.011s] (179/288) contextra-text::integration bm25f_field_weighting::test_bm25f_zero_panic_extreme_inputs
        PASS [   0.010s] (180/288) contextra-text::integration bm25f_field_weighting::test_bm25f_zero_weights_or_frequencies_return_zero
        PASS [   0.012s] (181/288) contextra-text::integration concurrent_metadata::test_concurrent_upserts_no_panic
        PASS [   0.012s] (182/288) contextra-text::integration concurrent_metadata::test_concurrent_upserts_stats_eventual_count
        PASS [   0.013s] (183/288) contextra-text::integration concurrent_metadata::test_sequential_large_batch_stats_correct
        PASS [   0.012s] (184/288) contextra-text::integration corrupt_blobs::corrupt_batch_posting_list_fails_search
        PASS [   0.012s] (185/288) contextra-text::integration corrupt_blobs::corrupt_forward_index_fails_delete_without_removing_anything
        PASS [   0.012s] (186/288) contextra-text::integration corrupt_blobs::tombstones_count_in_namespace_containing_zero
        PASS [   0.051s] (187/288) contextra-text::integration domain_compound_integration::test_legal_compounds_decomposition_at_least_20_cases
        PASS [   0.051s] (188/288) contextra-text::integration domain_compound_integration::test_medical_compounds_decomposition_at_least_20_cases
        PASS [   0.051s] (189/288) contextra-text::integration domain_compound_integration::test_protected_terms_are_not_decomposed
        PASS [   0.052s] (190/288) contextra-text::integration domain_vocab_quality::test_compound_splitter_before_after_domain_expansion_comparison
        PASS [   0.013s] (191/288) contextra-text::integration domain_vocab_quality::test_compound_splitter_sample_decomp
        PASS [   0.015s] (192/288) contextra-text::integration domain_vocab_quality::test_domain_vocabulary_cold_start_loading_performance
        PASS [   0.015s] (193/288) contextra-text::integration domain_vocab_quality::test_domain_vocabulary_sample_term_recognition
        PASS [   0.014s] (194/288) contextra-text::integration domain_vocab_quality::test_minimum_list_sizes
        PASS [   0.027s] (195/288) contextra-text::integration domain_vocab_quality::test_no_duplicates_and_valid_formatting
        PASS [   0.013s] (196/288) contextra-text::integration domain_vocab_quality::test_no_empty_lines_in_raw_data_blocks
        PASS [   0.016s] (197/288) contextra-text::integration domain_vocab_quality::test_stems_and_protected_terms_disjoint
        PASS [   0.018s] (198/288) contextra-text::integration domain_vocab_quality::test_umlaut_normalization_consistency
        PASS [   0.012s] (199/288) contextra-text::integration fault_injection_limits_test::test_inspect_key_lifecycle
        PASS [   0.010s] (200/288) contextra-text::integration fault_injection_limits_test::test_invalid_utf8_payload_returns_error
        PASS [   0.021s] (201/288) contextra-text::integration fault_injection_limits_test::test_oversized_payload_returns_capacity_exceeded
        PASS [   0.021s] (202/288) contextra-text::integration fault_injection_limits_test::test_oversized_query_returns_capacity_exceeded
        PASS [   0.015s] (203/288) contextra-text::integration index_purge_proptests::prop_compound_splitter_hyphenated_never_panic
        PASS [   0.017s] (204/288) contextra-text::integration index_purge_proptests::prop_compound_splitter_umlauts_and_sz_never_panic
        PASS [   0.018s] (205/288) contextra-text::integration index_purge_proptests::prop_tokenizer_case_and_normalization_determinism
        PASS [   0.012s] (206/288) contextra-text::integration index_purge_proptests::test_collection_purge_report_and_reloaded_search
        PASS [   0.011s] (207/288) contextra-text::integration index_purge_proptests::test_compile_protected_regex_valid_pattern
        PASS [   0.013s] (208/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_empty_and_short
        PASS [   0.013s] (209/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_exact_128_bytes
        PASS [   0.013s] (210/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_german_umlauts_and_sz
        PASS [   0.013s] (211/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_hyphenated_words
        PASS [   0.014s] (212/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_extend_vocabulary
        PASS [   0.012s] (213/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_language_code
        PASS [   0.013s] (214/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_with_min_length_boundaries
        PASS [   0.012s] (215/288) contextra-text::integration index_purge_proptests::test_index_purge_search_never_returns_purged_doc
        PASS [   0.012s] (216/288) contextra-text::integration index_purge_proptests::test_purge_search_non_retrieval_after_reload
        PASS [   0.013s] (217/288) contextra-text::integration index_purge_proptests::test_tokenizer_try_new_and_default
        PASS [   0.013s] (218/288) contextra-text::integration kennung_suche::ganze_kennung_findet_ihr_dokument
        PASS [   0.013s] (219/288) contextra-text::integration kennung_suche::gewoehnlicher_text_trifft_keine_kennung
        PASS [   0.013s] (220/288) contextra-text::integration kennung_suche::teil_einer_kennung_findet_ihr_dokument
        PASS [   0.070s] (221/288) contextra-text::integration pipeline_analyzer_tests::prop_normalization_idempotency_arbitrary_utf8
        PASS [   0.181s] (222/288) contextra-text::integration pipeline_analyzer_tests::prop_pipeline_arbitrary_utf8_never_panics_and_offsets_valid
        PASS [   0.011s] (223/288) contextra-text::integration pipeline_analyzer_tests::test_normalization_idempotency_and_special_cases
        PASS [   0.014s] (224/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_index_query_identity_and_fingerprint
        PASS [   0.012s] (225/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_limits_enforcement
        PASS [   0.014s] (226/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_token_offsets_strictly_on_char_boundaries
        PASS [   0.014s] (227/288) contextra-text::integration pipeline_identity_regression::test_pipeline_identity_point_search_recall
        PASS [   0.014s] (228/288) contextra-text::integration pipeline_identity_regression::test_snapshot_isolation_same_doc_id_update
        PASS [   0.014s] (229/288) contextra-text::integration pipeline_identity_regression::test_transaction_rollback_cleans_entry
        PASS [   0.011s] (230/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_declared_count_exceeds_buffer
        PASS [   0.010s] (231/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_doc_id_overflow
        PASS [   0.011s] (232/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_non_monotonic_deltas_rejected
        PASS [   0.011s] (233/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_trailing_bytes_rejected
        PASS [   0.010s] (234/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_truncated_payload
        PASS [   0.010s] (235/288) contextra-text::integration posting_roundtrip_tests::test_posting_empty_roundtrip
        PASS [   0.011s] (236/288) contextra-text::integration posting_roundtrip_tests::test_posting_single_and_multiblock_roundtrip
        PASS [   0.010s] (237/288) contextra-text::integration posting_roundtrip_tests::test_v2_golden_bytes_are_feature_independent
        PASS [   0.012s] (238/288) contextra-text::integration proptest_bm25_invariants::prop_1_bm25_score_strictly_positive_for_present_terms
        PASS [   0.012s] (239/288) contextra-text::integration proptest_bm25_invariants::prop_2_bm25_score_monotone_increasing_in_tf
        FAIL [   0.012s] (240/288) contextra-text::integration proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len
  stdout ───

    running 1 test
    test proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len ... FAILED

    failures:

    failures:
        proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 159 filtered out; finished in 0.00s

  stderr ───
    proptest: FileFailurePersistence::SourceParallel set, but failed to find lib.rs or main.rs

    thread 'proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len' panicked at crates/contextra-text/tests/proptest_bm25_invariants.rs:210:1:
    Test failed: Expected score(doc_len1=13783) > score(doc_len2=13784), got score1=0.7189131, score2=0.7189131 at crates/contextra-text/tests/proptest_bm25_invariants.rs:282.
    minimal failing input: tf = 7843, doc_len1 = 13783, doc_len_delta = 1, avg_doc_len = 5513.65, df = 1, n_delta = 0
    successes: 0
    local rejects: 0
    global rejects: 0

    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.011s] (241/288) contextra-text::integration proptest_bm25_invariants::prop_4_no_nan_output_for_valid_inputs
        PASS [   0.028s] (242/288) contextra-text::integration proptest_bm25_invariants::prop_5_tombstone_isolation_snapshot_semantics
        PASS [   0.015s] (243/288) contextra-text::integration rca_investigation::test_rca_investigation_full_suite
        PASS [   0.132s] (244/288) contextra-text::integration snapshot_concurrency_test::test_snapshot_concurrent_readers_writers_no_deadlock
        PASS [   0.186s] (245/288) contextra-text::integration snapshot_oracle_proptest::prop_memory_index_matches_oracle
        PASS [   0.081s] (246/288) contextra-text::integration tail_search::anfragespeicher_haengt_nicht_an_der_indexgroesse
        PASS [   0.011s] (247/288) contextra-text::integration tail_search::beschaedigte_listen_sind_corrupt
        PASS [   0.010s] (248/288) contextra-text::integration tail_search::bm25_params_default_entspricht_d156
        PASS [   0.013s] (249/288) contextra-text::integration tail_search::freeze_filtert_nach_sicht
        PASS [   0.013s] (250/288) contextra-text::integration tail_search::gleicher_slot_ist_idempotent_und_konflikte_scheitern
        PASS [   0.013s] (251/288) contextra-text::integration tail_search::k_und_parameter_werden_geprueft
        PASS [   0.013s] (252/288) contextra-text::integration tail_search::limits_greifen_ohne_teilzustand
        PASS [   0.013s] (253/288) contextra-text::integration tail_search::prop_from_decoded_fail_closed_und_rundlauf
        PASS [   0.013s] (254/288) contextra-text::integration tail_search::remap_lehnt_doppelte_ziele_und_max_slots_ab
        PASS [   0.115s] (255/288) contextra-text::integration tail_search::segment_plus_tail_gleicht_einem_tail
        PASS [   0.156s] (256/288) contextra-text::integration tail_search::statistik_stammt_nur_aus_allowed
        PASS [   0.084s] (257/288) contextra-text::integration tail_search::suche_gleicht_dem_flachen_scan
        PASS [   0.010s] (258/288) contextra-text::integration tail_search::tail_ist_send_und_sync
        PASS [   0.013s] (259/288) contextra-text::integration tail_search::text_tail_implementiert_sync_text_index
        PASS [   0.010s] (260/288) contextra-text::integration text_erasure_conformance::defaults_bound_term_commits_and_enable_dictionary_fallback
        PASS [   0.011s] (261/288) contextra-text::integration text_erasure_conformance::erasure_layer_has_no_blocking_executor_path
        PASS [   0.013s] (262/288) contextra-text::integration text_erasure_conformance::text_erasure_cursor_pagination_and_cancel
        PASS [   0.014s] (263/288) contextra-text::integration text_erasure_conformance::text_erasure_on_gate_accumulates_without_overwriting_scanner_scope
        PASS [   0.012s] (264/288) contextra-text::integration text_scanner_purger_tests::test_collection_wide_fast_purge
        PASS [   0.013s] (265/288) contextra-text::integration text_scanner_purger_tests::test_concurrency_purge_and_read
        PASS [   0.013s] (266/288) contextra-text::integration text_scanner_purger_tests::test_purge_and_bm25_score_equivalence
        PASS [   0.013s] (267/288) contextra-text::integration text_scanner_purger_tests::test_sabotage_unpurged_residual_detected
        PASS [   0.012s] (268/288) contextra-text::integration text_scanner_purger_tests::test_scanner_detects_unpurged_residual
        PASS [   0.011s] (269/288) contextra-text::integration text_scanner_purger_tests::test_scanner_positive_control_execution
        PASS [   0.012s] (270/288) contextra-text::integration text_scanner_purger_tests::test_unique_term_dictionary_purge
        PASS [   0.012s] (271/288) contextra-text::integration text_search_at_wrappers::test_bm25_scorer_search_at_snapshot_isolation
        PASS [   0.014s] (272/288) contextra-text::integration text_search_at_wrappers::test_german_index_compound_term_search_at
        PASS [   0.014s] (273/288) contextra-text::integration text_search_at_wrappers::test_german_index_search_at_snapshot_isolation
        PASS [   0.014s] (274/288) contextra-text::integration text_search_at_wrappers::test_wrappers_search_at_edge_cases
        PASS [   0.012s] (275/288) contextra-text::integration tombstone_read_your_writes::proof_deleted_doc_not_in_search_results
        PASS [   0.012s] (276/288) contextra-text::integration tombstone_read_your_writes::proof_tombstone_snapshot_isolation
        PASS [   0.012s] (277/288) contextra-text::integration tombstone_update::test_bm25_correct_after_tombstone_update
        PASS [   0.012s] (278/288) contextra-text::integration tombstone_update::test_multiple_updates_single_tombstone
        PASS [   0.012s] (279/288) contextra-text::integration tombstone_update::test_tombstone_update_no_eager_delete
        PASS [   0.064s] (280/288) contextra-text::integration wand_differential::prop_wand_differential_randomized_corpus
        PASS [   0.011s] (281/288) contextra-text::integration wand_differential::test_wand_bytes_deadline_stride_64_and_corrupt_err
        PASS [   0.016s] (282/288) contextra-text::integration wand_differential::test_wand_bytes_differential_multiblock_and_allowed
        PASS [   0.014s] (283/288) contextra-text::integration wand_differential::test_wand_edge_cases_deterministic
        PASS [   0.012s] (284/288) contextra-text::integration wand_tie_break_threshold::test_wand_tie_break_at_threshold_boundary
        PASS [   0.012s] (285/288) contextra-text::integration wand_tie_break_threshold::test_wand_tie_break_heterogeneous_scores_threshold_boundary
        PASS [   0.012s] (286/288) contextra-text::integration write_amplification::test_first_insert_io_count
        PASS [   0.012s] (287/288) contextra-text::integration write_amplification::test_resolve_tombstones_cleanup_count
        PASS [   0.012s] (288/288) contextra-text::integration write_amplification::test_tombstone_update_io_count
────────────
     Summary [  11.648s] 288 tests run: 287 passed, 1 failed, 1 skipped
        FAIL [   0.012s] (240/288) contextra-text::integration proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len
error: test run failed
```

## `stress__text__t2n_3` - FAIL

288 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.142s] (118/288) contextra-text tokenizer::tests::test_tokenizer_never_panics
        PASS [   0.016s] (119/288) contextra-text tokenizer::tests::test_tokenizers_panic_free_edge_cases
        PASS [   0.015s] (120/288) contextra-text tokenizer::tests::test_trie_caching_performance_bug_txt_002
        PASS [   0.014s] (121/288) contextra-text tokenizer::tests::test_try_new_constructors_succeed
        PASS [   0.015s] (122/288) contextra-text tokenizer::tests::test_umlaut_url_und_utf8_truncate_ohne_panic
        PASS [   0.015s] (123/288) contextra-text tokenizer::tests::test_url_email_protection_bug_txt_001
        PASS [   0.066s] (124/288) contextra-text wand::tests::test_block_max_wand_equivalence_and_pruning_performance
        PASS [   0.011s] (125/288) contextra-text wire::tests::beschaedigte_daten_sind_fehler
        PASS [   0.011s] (126/288) contextra-text wire::tests::golden_bytes_bleiben_lesbar_und_stabil
        PASS [   1.622s] (127/288) contextra-text inverted::tests::search_tests::test_high_frequency_term_resident_matches_cold
        PASS [   1.170s] (128/288) contextra-text tokenizer::tests::test_prop_high_density_multibyte_never_panics
        PASS [   0.014s] (129/288) contextra-text::integration analyzer_golden::anfrage_ist_dedupliziert_und_nach_bytes_sortiert
        PASS [   0.012s] (130/288) contextra-text::integration analyzer_golden::fingerprint_ist_festgehalten
        PASS [   0.062s] (131/288) contextra-text::integration analyzer_golden::analyse_ist_stabil
        PASS [   0.013s] (132/288) contextra-text::integration analyzer_golden::fingerprint_reagiert_auf_jeden_eingang
        PASS [   0.014s] (133/288) contextra-text::integration analyzer_golden::gewoehnliche_woerter_sind_keine_kennung
        PASS [   0.013s] (134/288) contextra-text::integration analyzer_golden::kennung_bleibt_als_ganzes_token
        PASS [   0.015s] (135/288) contextra-text::integration analyzer_golden::kennungen_bleiben_ganz_und_in_teilen
        PASS [   1.630s] (136/288) contextra-text inverted::tests::tx_tests::test_staged_stats_limit_exceeded
        PASS [   0.059s] (137/288) contextra-text::integration analyzer_golden::geschuetzte_fachbegriffe_ueberleben_den_stoppwortfilter
        PASS [   0.014s] (138/288) contextra-text::integration analyzer_golden::komposita_haben_inkrement_null
        PASS [   0.016s] (139/288) contextra-text::integration analyzer_golden::komposita_golden_liste_und_abweichungen
        PASS [   0.015s] (140/288) contextra-text::integration analyzer_golden::kurze_teile_werden_nicht_indiziert
        PASS [   0.014s] (141/288) contextra-text::integration analyzer_golden::nur_die_gefaltete_form_wird_emittiert
        PASS [   0.015s] (142/288) contextra-text::integration analyzer_golden::paragraphenangabe_ganz_und_in_teilen
        PASS [   0.014s] (143/288) contextra-text::integration analyzer_golden::pflichtbegriffe_teilen_einen_term_mit_dem_dokument
        PASS [   0.014s] (144/288) contextra-text::integration analyzer_golden::segmentgrenze_wird_in_splitter_limit_hits_gezaehlt
        PASS [   0.014s] (145/288) contextra-text::integration analyzer_golden::sprache_waehlt_die_stoppwortliste
        PASS [   0.015s] (146/288) contextra-text::integration analyzer_golden::tail_entfernen_und_umschluesseln
        PASS [   0.014s] (147/288) contextra-text::integration analyzer_golden::ueberlanges_wort_bleibt_ungeteilt_und_wird_gezaehlt
        PASS [   0.013s] (148/288) contextra-text::integration analyzer_golden::zerlegte_umlaute_werden_wie_zusammengesetzte_gefaltet
        PASS [   0.015s] (149/288) contextra-text::integration analyzer_golden::zu_grosse_eingabe_wird_abgewiesen_statt_abgeschnitten
        PASS [   0.016s] (150/288) contextra-text::integration audit_inspection::inspect_20_compounds
        PASS [   0.016s] (151/288) contextra-text::integration audit_inspection::inspect_umlaut_bimap
        PASS [   0.021s] (152/288) contextra-text::integration audit_inspection::test_b3_avgdl_consistency_100_insert_50_delete
        PASS [   0.014s] (153/288) contextra-text::integration audit_inspection::test_b6_morphology_idempotency_and_proper_nouns
        PASS [   0.017s] (154/288) contextra-text::integration bm25_candidate_stream::test_stream_deduplication_across_reloads
        PASS [   0.035s] (155/288) contextra-text::integration audit_inspection::test_b5_wand_vs_bruteforce_1000_docs_3_terms
        PASS [   0.021s] (156/288) contextra-text::integration bm25_candidate_stream::test_stream_batching_and_exact_sizes
        PASS [   0.013s] (157/288) contextra-text::integration bm25_candidate_stream::test_stream_empty_query_and_no_hits
        PASS [   0.023s] (158/288) contextra-text::integration bm25_candidate_stream::test_stream_laziness_measurement
        PASS [   0.021s] (159/288) contextra-text::integration bm25_candidate_stream::test_stream_matches_full_search_ordering
        PASS [   0.015s] (160/288) contextra-text::integration bm25_candidate_stream::test_stream_snapshot_isolation
        PASS [   0.011s] (161/288) contextra-text::integration bm25_edge_cases::test_bm25_avg_doc_len_zero
        PASS [   0.011s] (162/288) contextra-text::integration bm25_edge_cases::test_bm25_b_one
        PASS [   0.012s] (163/288) contextra-text::integration bm25_edge_cases::test_bm25_b_zero
        PASS [   0.011s] (164/288) contextra-text::integration bm25_edge_cases::test_bm25_df_greater_than_n
        PASS [   0.012s] (165/288) contextra-text::integration bm25_edge_cases::test_bm25_df_zero
        PASS [   0.012s] (166/288) contextra-text::integration bm25_edge_cases::test_bm25_doc_len_zero
        PASS [   0.011s] (167/288) contextra-text::integration bm25_edge_cases::test_bm25_k1_zero
        PASS [   0.012s] (168/288) contextra-text::integration bm25_edge_cases::test_bm25_n_zero
        PASS [   0.012s] (169/288) contextra-text::integration bm25_edge_cases::test_bm25_tf_u32_max
        PASS [   0.011s] (170/288) contextra-text::integration bm25_edge_cases::test_bm25_tf_zero
        PASS [   0.011s] (171/288) contextra-text::integration bm25_reference_values::test_bm25_known_reference_value
        PASS [   0.011s] (172/288) contextra-text::integration bm25_reference_values::test_bm25_reference_table
        PASS [   0.011s] (173/288) contextra-text::integration bm25_reference_values::test_bm25f_reference_value
        PASS [   0.011s] (174/288) contextra-text::integration bm25f_field_weighting::test_bm25f_degeneration_exact_match_single_field
        PASS [   0.011s] (175/288) contextra-text::integration bm25f_field_weighting::test_bm25f_struct_integration
        PASS [   0.011s] (176/288) contextra-text::integration bm25f_field_weighting::test_bm25f_title_body_context_prefix_weighting
        PASS [   0.011s] (177/288) contextra-text::integration bm25f_field_weighting::test_bm25f_zero_panic_extreme_inputs
        PASS [   0.011s] (178/288) contextra-text::integration bm25f_field_weighting::test_bm25f_zero_weights_or_frequencies_return_zero
        PASS [   0.012s] (179/288) contextra-text::integration concurrent_metadata::test_concurrent_upserts_no_panic
        PASS [   0.014s] (180/288) contextra-text::integration concurrent_metadata::test_concurrent_upserts_stats_eventual_count
        PASS [   0.015s] (181/288) contextra-text::integration concurrent_metadata::test_sequential_large_batch_stats_correct
        PASS [   0.013s] (182/288) contextra-text::integration corrupt_blobs::corrupt_batch_posting_list_fails_search
        PASS [   0.014s] (183/288) contextra-text::integration corrupt_blobs::corrupt_forward_index_fails_delete_without_removing_anything
        PASS [   0.013s] (184/288) contextra-text::integration corrupt_blobs::tombstones_count_in_namespace_containing_zero
        PASS [   0.059s] (185/288) contextra-text::integration domain_compound_integration::test_legal_compounds_decomposition_at_least_20_cases
        PASS [   0.058s] (186/288) contextra-text::integration domain_compound_integration::test_medical_compounds_decomposition_at_least_20_cases
        PASS [   0.058s] (187/288) contextra-text::integration domain_compound_integration::test_protected_terms_are_not_decomposed
        PASS [   0.057s] (188/288) contextra-text::integration domain_vocab_quality::test_compound_splitter_before_after_domain_expansion_comparison
        PASS [   0.015s] (189/288) contextra-text::integration domain_vocab_quality::test_compound_splitter_sample_decomp
        PASS [   0.015s] (190/288) contextra-text::integration domain_vocab_quality::test_domain_vocabulary_cold_start_loading_performance
        PASS [   0.015s] (191/288) contextra-text::integration domain_vocab_quality::test_minimum_list_sizes
        PASS [   0.017s] (192/288) contextra-text::integration domain_vocab_quality::test_domain_vocabulary_sample_term_recognition
        PASS [   0.014s] (193/288) contextra-text::integration domain_vocab_quality::test_no_empty_lines_in_raw_data_blocks
        PASS [   0.030s] (194/288) contextra-text::integration domain_vocab_quality::test_no_duplicates_and_valid_formatting
        PASS [   0.018s] (195/288) contextra-text::integration domain_vocab_quality::test_stems_and_protected_terms_disjoint
        PASS [   0.014s] (196/288) contextra-text::integration fault_injection_limits_test::test_inspect_key_lifecycle
        PASS [   0.020s] (197/288) contextra-text::integration domain_vocab_quality::test_umlaut_normalization_consistency
        PASS [   0.013s] (198/288) contextra-text::integration fault_injection_limits_test::test_invalid_utf8_payload_returns_error
        PASS [   0.026s] (199/288) contextra-text::integration fault_injection_limits_test::test_oversized_payload_returns_capacity_exceeded
        PASS [   0.023s] (200/288) contextra-text::integration fault_injection_limits_test::test_oversized_query_returns_capacity_exceeded
        PASS [   0.017s] (201/288) contextra-text::integration index_purge_proptests::prop_compound_splitter_hyphenated_never_panic
        PASS [   0.017s] (202/288) contextra-text::integration index_purge_proptests::prop_compound_splitter_umlauts_and_sz_never_panic
        PASS [   0.013s] (203/288) contextra-text::integration index_purge_proptests::test_collection_purge_report_and_reloaded_search
        PASS [   0.020s] (204/288) contextra-text::integration index_purge_proptests::prop_tokenizer_case_and_normalization_determinism
        PASS [   0.012s] (205/288) contextra-text::integration index_purge_proptests::test_compile_protected_regex_valid_pattern
        PASS [   0.014s] (206/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_empty_and_short
        PASS [   0.014s] (207/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_exact_128_bytes
        PASS [   0.014s] (208/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_german_umlauts_and_sz
        PASS [   0.014s] (209/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_hyphenated_words
        PASS [   0.015s] (210/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_extend_vocabulary
        PASS [   0.015s] (211/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_language_code
        PASS [   0.014s] (212/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_with_min_length_boundaries
        PASS [   0.014s] (213/288) contextra-text::integration index_purge_proptests::test_index_purge_search_never_returns_purged_doc
        PASS [   0.014s] (214/288) contextra-text::integration index_purge_proptests::test_purge_search_non_retrieval_after_reload
        PASS [   0.015s] (215/288) contextra-text::integration index_purge_proptests::test_tokenizer_try_new_and_default
        PASS [   0.014s] (216/288) contextra-text::integration kennung_suche::ganze_kennung_findet_ihr_dokument
        PASS [   0.014s] (217/288) contextra-text::integration kennung_suche::teil_einer_kennung_findet_ihr_dokument
        PASS [   0.015s] (218/288) contextra-text::integration kennung_suche::gewoehnlicher_text_trifft_keine_kennung
        PASS [   0.075s] (219/288) contextra-text::integration pipeline_analyzer_tests::prop_normalization_idempotency_arbitrary_utf8
        PASS [   0.012s] (220/288) contextra-text::integration pipeline_analyzer_tests::test_normalization_idempotency_and_special_cases
        PASS [   0.015s] (221/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_index_query_identity_and_fingerprint
        PASS [   0.013s] (222/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_limits_enforcement
        PASS [   0.015s] (223/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_token_offsets_strictly_on_char_boundaries
        PASS [   0.016s] (224/288) contextra-text::integration pipeline_identity_regression::test_pipeline_identity_point_search_recall
        PASS [   0.705s] (225/288) contextra-text::integration bm25_candidate_stream::test_stream_depth_limit_max_search_k
        PASS [   0.016s] (226/288) contextra-text::integration pipeline_identity_regression::test_snapshot_isolation_same_doc_id_update
        PASS [   0.011s] (227/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_declared_count_exceeds_buffer
        PASS [   0.014s] (228/288) contextra-text::integration pipeline_identity_regression::test_transaction_rollback_cleans_entry
        PASS [   0.012s] (229/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_doc_id_overflow
        PASS [   0.010s] (230/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_non_monotonic_deltas_rejected
        PASS [   0.187s] (231/288) contextra-text::integration pipeline_analyzer_tests::prop_pipeline_arbitrary_utf8_never_panics_and_offsets_valid
        PASS [   0.011s] (232/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_truncated_payload
        PASS [   0.012s] (233/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_trailing_bytes_rejected
        PASS [   0.011s] (234/288) contextra-text::integration posting_roundtrip_tests::test_posting_empty_roundtrip
        PASS [   0.011s] (235/288) contextra-text::integration posting_roundtrip_tests::test_posting_single_and_multiblock_roundtrip
        PASS [   0.011s] (236/288) contextra-text::integration posting_roundtrip_tests::test_v2_golden_bytes_are_feature_independent
        PASS [   0.013s] (237/288) contextra-text::integration proptest_bm25_invariants::prop_1_bm25_score_strictly_positive_for_present_terms
        PASS [   0.013s] (238/288) contextra-text::integration proptest_bm25_invariants::prop_2_bm25_score_monotone_increasing_in_tf
        PASS [   0.012s] (239/288) contextra-text::integration proptest_bm25_invariants::prop_4_no_nan_output_for_valid_inputs
        FAIL [   0.013s] (240/288) contextra-text::integration proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len
  stdout ───

    running 1 test
    test proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len ... FAILED

    failures:

    failures:
        proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 159 filtered out; finished in 0.00s

  stderr ───
    proptest: FileFailurePersistence::SourceParallel set, but failed to find lib.rs or main.rs

    thread 'proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len' panicked at crates/contextra-text/tests/proptest_bm25_invariants.rs:210:1:
    Test failed: Expected score(doc_len1=13783) > score(doc_len2=13784), got score1=0.7189131, score2=0.7189131 at crates/contextra-text/tests/proptest_bm25_invariants.rs:282.
    minimal failing input: tf = 7843, doc_len1 = 13783, doc_len_delta = 1, avg_doc_len = 5513.65, df = 1, n_delta = 0
    successes: 0
    local rejects: 0
    global rejects: 0

    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.018s] (241/288) contextra-text::integration rca_investigation::test_rca_investigation_full_suite
        PASS [   0.033s] (242/288) contextra-text::integration proptest_bm25_invariants::prop_5_tombstone_isolation_snapshot_semantics
        PASS [   0.132s] (243/288) contextra-text::integration snapshot_concurrency_test::test_snapshot_concurrent_readers_writers_no_deadlock
        PASS [   0.112s] (244/288) contextra-text::integration tail_search::anfragespeicher_haengt_nicht_an_der_indexgroesse
        PASS [   0.012s] (245/288) contextra-text::integration tail_search::beschaedigte_listen_sind_corrupt
        PASS [   0.011s] (246/288) contextra-text::integration tail_search::bm25_params_default_entspricht_d156
        PASS [   0.014s] (247/288) contextra-text::integration tail_search::freeze_filtert_nach_sicht
        PASS [   0.015s] (248/288) contextra-text::integration tail_search::gleicher_slot_ist_idempotent_und_konflikte_scheitern
        PASS [   0.014s] (249/288) contextra-text::integration tail_search::k_und_parameter_werden_geprueft
        PASS [   0.014s] (250/288) contextra-text::integration tail_search::limits_greifen_ohne_teilzustand
        PASS [   0.014s] (251/288) contextra-text::integration tail_search::prop_from_decoded_fail_closed_und_rundlauf
        PASS [   0.014s] (252/288) contextra-text::integration tail_search::remap_lehnt_doppelte_ziele_und_max_slots_ab
        PASS [   0.220s] (253/288) contextra-text::integration snapshot_oracle_proptest::prop_memory_index_matches_oracle
        PASS [   0.116s] (254/288) contextra-text::integration tail_search::segment_plus_tail_gleicht_einem_tail
        PASS [   0.011s] (255/288) contextra-text::integration tail_search::tail_ist_send_und_sync
        PASS [   0.088s] (256/288) contextra-text::integration tail_search::suche_gleicht_dem_flachen_scan
        PASS [   0.014s] (257/288) contextra-text::integration tail_search::text_tail_implementiert_sync_text_index
        PASS [   0.011s] (258/288) contextra-text::integration text_erasure_conformance::defaults_bound_term_commits_and_enable_dictionary_fallback
        PASS [   0.012s] (259/288) contextra-text::integration text_erasure_conformance::erasure_layer_has_no_blocking_executor_path
        PASS [   0.013s] (260/288) contextra-text::integration text_erasure_conformance::text_erasure_cursor_pagination_and_cancel
        PASS [   0.013s] (261/288) contextra-text::integration text_erasure_conformance::text_erasure_on_gate_accumulates_without_overwriting_scanner_scope
        PASS [   0.162s] (262/288) contextra-text::integration tail_search::statistik_stammt_nur_aus_allowed
        PASS [   0.014s] (263/288) contextra-text::integration text_scanner_purger_tests::test_collection_wide_fast_purge
        PASS [   0.013s] (264/288) contextra-text::integration text_scanner_purger_tests::test_concurrency_purge_and_read
        PASS [   0.014s] (265/288) contextra-text::integration text_scanner_purger_tests::test_purge_and_bm25_score_equivalence
        PASS [   0.014s] (266/288) contextra-text::integration text_scanner_purger_tests::test_sabotage_unpurged_residual_detected
        PASS [   0.014s] (267/288) contextra-text::integration text_scanner_purger_tests::test_scanner_detects_unpurged_residual
        PASS [   0.013s] (268/288) contextra-text::integration text_scanner_purger_tests::test_scanner_positive_control_execution
        PASS [   0.014s] (269/288) contextra-text::integration text_scanner_purger_tests::test_unique_term_dictionary_purge
        PASS [   0.013s] (270/288) contextra-text::integration text_search_at_wrappers::test_bm25_scorer_search_at_snapshot_isolation
        PASS [   0.015s] (271/288) contextra-text::integration text_search_at_wrappers::test_german_index_compound_term_search_at
        PASS [   0.015s] (272/288) contextra-text::integration text_search_at_wrappers::test_wrappers_search_at_edge_cases
        PASS [   0.015s] (273/288) contextra-text::integration text_search_at_wrappers::test_german_index_search_at_snapshot_isolation
        PASS [   0.012s] (274/288) contextra-text::integration tombstone_read_your_writes::proof_deleted_doc_not_in_search_results
        PASS [   0.013s] (275/288) contextra-text::integration tombstone_read_your_writes::proof_tombstone_snapshot_isolation
        PASS [   0.013s] (276/288) contextra-text::integration tombstone_update::test_bm25_correct_after_tombstone_update
        PASS [   0.013s] (277/288) contextra-text::integration tombstone_update::test_multiple_updates_single_tombstone
        PASS [   0.013s] (278/288) contextra-text::integration tombstone_update::test_tombstone_update_no_eager_delete
        PASS [   0.012s] (279/288) contextra-text::integration wand_differential::test_wand_bytes_deadline_stride_64_and_corrupt_err
        PASS [   0.017s] (280/288) contextra-text::integration wand_differential::test_wand_bytes_differential_multiblock_and_allowed
        PASS [   0.015s] (281/288) contextra-text::integration wand_differential::test_wand_edge_cases_deterministic
        PASS [   0.013s] (282/288) contextra-text::integration wand_tie_break_threshold::test_wand_tie_break_at_threshold_boundary
        PASS [   0.012s] (283/288) contextra-text::integration wand_tie_break_threshold::test_wand_tie_break_heterogeneous_scores_threshold_boundary
        PASS [   0.014s] (284/288) contextra-text::integration write_amplification::test_first_insert_io_count
        PASS [   0.013s] (285/288) contextra-text::integration write_amplification::test_resolve_tombstones_cleanup_count
        PASS [   0.013s] (286/288) contextra-text::integration write_amplification::test_tombstone_update_io_count
        PASS [   0.078s] (287/288) contextra-text::integration wand_differential::prop_wand_differential_randomized_corpus
        PASS [   2.596s] (288/288) contextra-text::integration alloc_profiler::alloc_budget_gate
────────────
     Summary [   3.741s] 288 tests run: 287 passed, 1 failed, 1 skipped
        FAIL [   0.013s] (240/288) contextra-text::integration proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len
error: test run failed
```

## `stress__text__par_4` - FAIL

288 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 2 Waermepause(n): Zeitgrenzen in Tests nicht wertbar

```
        PASS [   0.082s] (126/288) contextra-text::integration analyzer_golden::analyse_ist_stabil
        PASS [   0.017s] (127/288) contextra-text::integration analyzer_golden::fingerprint_ist_festgehalten
        PASS [   0.019s] (128/288) contextra-text::integration analyzer_golden::fingerprint_reagiert_auf_jeden_eingang
        PASS [   0.019s] (129/288) contextra-text::integration analyzer_golden::gewoehnliche_woerter_sind_keine_kennung
        PASS [   0.193s] (130/288) contextra-text tokenizer::tests::test_tokenizer_never_panics
        PASS [   0.016s] (131/288) contextra-text::integration analyzer_golden::kennung_bleibt_als_ganzes_token
        PASS [   0.243s] (132/288) contextra-text tokenizer::tests::test_german_tokenizer_never_panics
        PASS [   0.019s] (133/288) contextra-text::integration analyzer_golden::kennungen_bleiben_ganz_und_in_teilen
        PASS [   0.021s] (134/288) contextra-text::integration analyzer_golden::komposita_golden_liste_und_abweichungen
        PASS [   0.020s] (135/288) contextra-text::integration analyzer_golden::komposita_haben_inkrement_null
        PASS [   0.022s] (136/288) contextra-text::integration analyzer_golden::kurze_teile_werden_nicht_indiziert
        PASS [   0.020s] (137/288) contextra-text::integration analyzer_golden::nur_die_gefaltete_form_wird_emittiert
        PASS [   0.021s] (138/288) contextra-text::integration analyzer_golden::paragraphenangabe_ganz_und_in_teilen
        PASS [   0.087s] (139/288) contextra-text::integration analyzer_golden::geschuetzte_fachbegriffe_ueberleben_den_stoppwortfilter
        PASS [   0.020s] (140/288) contextra-text::integration analyzer_golden::pflichtbegriffe_teilen_einen_term_mit_dem_dokument
        PASS [   0.020s] (141/288) contextra-text::integration analyzer_golden::segmentgrenze_wird_in_splitter_limit_hits_gezaehlt
        PASS [   0.018s] (142/288) contextra-text::integration analyzer_golden::tail_entfernen_und_umschluesseln
        PASS [   0.021s] (143/288) contextra-text::integration analyzer_golden::sprache_waehlt_die_stoppwortliste
        PASS [   0.019s] (144/288) contextra-text::integration analyzer_golden::ueberlanges_wort_bleibt_ungeteilt_und_wird_gezaehlt
        PASS [   0.018s] (145/288) contextra-text::integration analyzer_golden::zu_grosse_eingabe_wird_abgewiesen_statt_abgeschnitten
        PASS [   0.022s] (146/288) contextra-text::integration analyzer_golden::zerlegte_umlaute_werden_wie_zusammengesetzte_gefaltet
        PASS [   0.021s] (147/288) contextra-text::integration audit_inspection::inspect_20_compounds
        PASS [   0.019s] (148/288) contextra-text::integration audit_inspection::inspect_umlaut_bimap
        PASS [   0.031s] (149/288) contextra-text::integration bm25_candidate_stream::test_stream_batching_and_exact_sizes
        PASS [   0.036s] (150/288) contextra-text::integration audit_inspection::test_b6_morphology_idempotency_and_proper_nouns
        PASS [   0.049s] (151/288) contextra-text::integration audit_inspection::test_b3_avgdl_consistency_100_insert_50_delete
        PASS [   0.050s] (152/288) contextra-text::integration audit_inspection::test_b5_wand_vs_bruteforce_1000_docs_3_terms
        PASS [   0.024s] (153/288) contextra-text::integration bm25_candidate_stream::test_stream_deduplication_across_reloads
        PASS [   0.018s] (154/288) contextra-text::integration bm25_candidate_stream::test_stream_empty_query_and_no_hits
        PASS [   0.032s] (155/288) contextra-text::integration bm25_candidate_stream::test_stream_laziness_measurement
        PASS [   0.019s] (156/288) contextra-text::integration bm25_candidate_stream::test_stream_snapshot_isolation
        PASS [   0.029s] (157/288) contextra-text::integration bm25_candidate_stream::test_stream_matches_full_search_ordering
        PASS [   0.016s] (158/288) contextra-text::integration bm25_edge_cases::test_bm25_avg_doc_len_zero
        PASS [   0.015s] (159/288) contextra-text::integration bm25_edge_cases::test_bm25_b_one
        PASS [   0.015s] (160/288) contextra-text::integration bm25_edge_cases::test_bm25_b_zero
        PASS [   0.015s] (161/288) contextra-text::integration bm25_edge_cases::test_bm25_df_greater_than_n
        PASS [   0.014s] (162/288) contextra-text::integration bm25_edge_cases::test_bm25_df_zero
        PASS [   0.014s] (163/288) contextra-text::integration bm25_edge_cases::test_bm25_doc_len_zero
        PASS [   0.014s] (164/288) contextra-text::integration bm25_edge_cases::test_bm25_k1_zero
        PASS [   0.013s] (165/288) contextra-text::integration bm25_edge_cases::test_bm25_n_zero
        PASS [   0.015s] (166/288) contextra-text::integration bm25_edge_cases::test_bm25_tf_u32_max
        PASS [   0.015s] (167/288) contextra-text::integration bm25_reference_values::test_bm25_known_reference_value
        PASS [   0.016s] (168/288) contextra-text::integration bm25_edge_cases::test_bm25_tf_zero
        PASS [   0.015s] (169/288) contextra-text::integration bm25_reference_values::test_bm25_reference_table
        PASS [   0.015s] (170/288) contextra-text::integration bm25_reference_values::test_bm25f_reference_value
        PASS [   0.015s] (171/288) contextra-text::integration bm25f_field_weighting::test_bm25f_degeneration_exact_match_single_field
        PASS [   0.016s] (172/288) contextra-text::integration bm25f_field_weighting::test_bm25f_struct_integration
        PASS [   0.014s] (173/288) contextra-text::integration bm25f_field_weighting::test_bm25f_title_body_context_prefix_weighting
        PASS [   0.016s] (174/288) contextra-text::integration bm25f_field_weighting::test_bm25f_zero_panic_extreme_inputs
        PASS [   0.015s] (175/288) contextra-text::integration bm25f_field_weighting::test_bm25f_zero_weights_or_frequencies_return_zero
        PASS [   0.018s] (176/288) contextra-text::integration concurrent_metadata::test_concurrent_upserts_no_panic
        PASS [   0.016s] (177/288) contextra-text::integration concurrent_metadata::test_concurrent_upserts_stats_eventual_count
        PASS [   0.018s] (178/288) contextra-text::integration concurrent_metadata::test_sequential_large_batch_stats_correct
        PASS [   0.016s] (179/288) contextra-text::integration corrupt_blobs::corrupt_forward_index_fails_delete_without_removing_anything
        PASS [   0.018s] (180/288) contextra-text::integration corrupt_blobs::corrupt_batch_posting_list_fails_search
        PASS [   0.017s] (181/288) contextra-text::integration corrupt_blobs::tombstones_count_in_namespace_containing_zero
        PASS [   0.082s] (182/288) contextra-text::integration domain_compound_integration::test_medical_compounds_decomposition_at_least_20_cases
        PASS [   0.084s] (183/288) contextra-text::integration domain_compound_integration::test_legal_compounds_decomposition_at_least_20_cases
        PASS [   0.020s] (184/288) contextra-text::integration domain_vocab_quality::test_compound_splitter_sample_decomp
        PASS [   0.091s] (185/288) contextra-text::integration domain_compound_integration::test_protected_terms_are_not_decomposed
        PASS [   0.020s] (186/288) contextra-text::integration domain_vocab_quality::test_domain_vocabulary_cold_start_loading_performance
        PASS [   0.024s] (187/288) contextra-text::integration domain_vocab_quality::test_domain_vocabulary_sample_term_recognition
        PASS [   0.023s] (188/288) contextra-text::integration domain_vocab_quality::test_minimum_list_sizes
        PASS [   0.082s] (189/288) contextra-text::integration domain_vocab_quality::test_compound_splitter_before_after_domain_expansion_comparison
        PASS [   0.019s] (190/288) contextra-text::integration domain_vocab_quality::test_no_empty_lines_in_raw_data_blocks
        PASS [   0.044s] (191/288) contextra-text::integration domain_vocab_quality::test_no_duplicates_and_valid_formatting
        PASS [   0.016s] (192/288) contextra-text::integration fault_injection_limits_test::test_inspect_key_lifecycle
        PASS [   0.023s] (193/288) contextra-text::integration domain_vocab_quality::test_stems_and_protected_terms_disjoint
        PASS [   0.028s] (194/288) contextra-text::integration domain_vocab_quality::test_umlaut_normalization_consistency
        PASS [   0.015s] (195/288) contextra-text::integration fault_injection_limits_test::test_invalid_utf8_payload_returns_error
        PASS [   0.027s] (196/288) contextra-text::integration fault_injection_limits_test::test_oversized_payload_returns_capacity_exceeded
        PASS [   0.029s] (197/288) contextra-text::integration fault_injection_limits_test::test_oversized_query_returns_capacity_exceeded
        PASS [   0.023s] (198/288) contextra-text::integration index_purge_proptests::prop_compound_splitter_hyphenated_never_panic
        PASS [   0.025s] (199/288) contextra-text::integration index_purge_proptests::prop_compound_splitter_umlauts_and_sz_never_panic
        PASS [   0.018s] (200/288) contextra-text::integration index_purge_proptests::test_collection_purge_report_and_reloaded_search
        PASS [   0.024s] (201/288) contextra-text::integration index_purge_proptests::prop_tokenizer_case_and_normalization_determinism
        PASS [   0.016s] (202/288) contextra-text::integration index_purge_proptests::test_compile_protected_regex_valid_pattern
        PASS [   0.019s] (203/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_empty_and_short
        PASS [   0.020s] (204/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_exact_128_bytes
        PASS [   0.018s] (205/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_german_umlauts_and_sz
        PASS [   0.019s] (206/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_hyphenated_words
        PASS [   0.023s] (207/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_extend_vocabulary
        PASS [   0.018s] (208/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_language_code
        PASS [   0.018s] (209/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_with_min_length_boundaries
        PASS [   0.018s] (210/288) contextra-text::integration index_purge_proptests::test_index_purge_search_never_returns_purged_doc
        PASS [   0.017s] (211/288) contextra-text::integration index_purge_proptests::test_purge_search_non_retrieval_after_reload
        PASS [   0.021s] (212/288) contextra-text::integration index_purge_proptests::test_tokenizer_try_new_and_default
        PASS [   0.018s] (213/288) contextra-text::integration kennung_suche::gewoehnlicher_text_trifft_keine_kennung
        PASS [   0.020s] (214/288) contextra-text::integration kennung_suche::ganze_kennung_findet_ihr_dokument
        PASS [   0.021s] (215/288) contextra-text::integration kennung_suche::teil_einer_kennung_findet_ihr_dokument
        PASS [   0.015s] (216/288) contextra-text::integration pipeline_analyzer_tests::test_normalization_idempotency_and_special_cases
        PASS [   0.020s] (217/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_index_query_identity_and_fingerprint
        PASS [   0.017s] (218/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_limits_enforcement
        PASS [   0.019s] (219/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_token_offsets_strictly_on_char_boundaries
        PASS [   0.021s] (220/288) contextra-text::integration pipeline_identity_regression::test_pipeline_identity_point_search_recall
        PASS [   0.020s] (221/288) contextra-text::integration pipeline_identity_regression::test_snapshot_isolation_same_doc_id_update
        PASS [   0.134s] (222/288) contextra-text::integration pipeline_analyzer_tests::prop_normalization_idempotency_arbitrary_utf8
        PASS [   0.034s] (223/288) contextra-text::integration pipeline_identity_regression::test_transaction_rollback_cleans_entry
        PASS [   0.030s] (224/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_declared_count_exceeds_buffer
        PASS [   0.015s] (225/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_doc_id_overflow
        PASS [   0.015s] (226/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_non_monotonic_deltas_rejected
        PASS [   0.015s] (227/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_trailing_bytes_rejected
        PASS [   0.015s] (228/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_truncated_payload
        PASS [   0.014s] (229/288) contextra-text::integration posting_roundtrip_tests::test_posting_empty_roundtrip
        PASS [   0.015s] (230/288) contextra-text::integration posting_roundtrip_tests::test_posting_single_and_multiblock_roundtrip

# [THERMAL] Pause bei 89.4 C >= 85.0 C
        PASS [   8.512s] (231/288) contextra-text::integration posting_roundtrip_tests::test_v2_golden_bytes_are_feature_independent
        PASS [   8.509s] (232/288) contextra-text::integration proptest_bm25_invariants::prop_1_bm25_score_strictly_positive_for_present_terms
        PASS [   0.012s] (233/288) contextra-text::integration proptest_bm25_invariants::prop_2_bm25_score_monotone_increasing_in_tf
        FAIL [   0.012s] (234/288) contextra-text::integration proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len
  stdout ───

    running 1 test
    test proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len ... FAILED

    failures:

    failures:
        proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 159 filtered out; finished in 0.00s

  stderr ───
    proptest: FileFailurePersistence::SourceParallel set, but failed to find lib.rs or main.rs

    thread 'proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len' panicked at crates/contextra-text/tests/proptest_bm25_invariants.rs:210:1:
    Test failed: Expected score(doc_len1=13783) > score(doc_len2=13784), got score1=0.7189131, score2=0.7189131 at crates/contextra-text/tests/proptest_bm25_invariants.rs:282.
    minimal failing input: tf = 7843, doc_len1 = 13783, doc_len_delta = 1, avg_doc_len = 5513.65, df = 1, n_delta = 0
    successes: 0
    local rejects: 0
    global rejects: 0

    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.013s] (235/288) contextra-text::integration proptest_bm25_invariants::prop_4_no_nan_output_for_valid_inputs
        PASS [   8.767s] (236/288) contextra-text::integration pipeline_analyzer_tests::prop_pipeline_arbitrary_utf8_never_panics_and_offsets_valid
        PASS [   0.027s] (237/288) contextra-text::integration rca_investigation::test_rca_investigation_full_suite
        PASS [   0.047s] (238/288) contextra-text::integration proptest_bm25_invariants::prop_5_tombstone_isolation_snapshot_semantics

# [THERMAL] Fortgesetzt bei 76.4 C nach 9 s
        PASS [   0.135s] (239/288) contextra-text::integration tail_search::anfragespeicher_haengt_nicht_an_der_indexgroesse
        PASS [   0.146s] (240/288) contextra-text::integration snapshot_concurrency_test::test_snapshot_concurrent_readers_writers_no_deadlock
        PASS [   0.015s] (241/288) contextra-text::integration tail_search::bm25_params_default_entspricht_d156
        PASS [   0.015s] (242/288) contextra-text::integration tail_search::beschaedigte_listen_sind_corrupt
        PASS [   0.020s] (243/288) contextra-text::integration tail_search::gleicher_slot_ist_idempotent_und_konflikte_scheitern
        PASS [   0.023s] (244/288) contextra-text::integration tail_search::freeze_filtert_nach_sicht
        PASS [   0.021s] (245/288) contextra-text::integration tail_search::k_und_parameter_werden_geprueft
        PASS [   0.022s] (246/288) contextra-text::integration tail_search::limits_greifen_ohne_teilzustand
        PASS [   0.021s] (247/288) contextra-text::integration tail_search::prop_from_decoded_fail_closed_und_rundlauf
        PASS [   0.021s] (248/288) contextra-text::integration tail_search::remap_lehnt_doppelte_ziele_und_max_slots_ab
        PASS [   9.555s] (249/288) contextra-text::integration bm25_candidate_stream::test_stream_depth_limit_max_search_k
        PASS [   0.312s] (250/288) contextra-text::integration snapshot_oracle_proptest::prop_memory_index_matches_oracle
        PASS [   0.017s] (251/288) contextra-text::integration tail_search::tail_ist_send_und_sync
        PASS [   0.021s] (252/288) contextra-text::integration tail_search::text_tail_implementiert_sync_text_index
        PASS [   0.015s] (253/288) contextra-text::integration text_erasure_conformance::defaults_bound_term_commits_and_enable_dictionary_fallback
        PASS [   0.016s] (254/288) contextra-text::integration text_erasure_conformance::erasure_layer_has_no_blocking_executor_path
        PASS [   0.177s] (255/288) contextra-text::integration tail_search::segment_plus_tail_gleicht_einem_tail
        PASS [   0.019s] (256/288) contextra-text::integration text_erasure_conformance::text_erasure_cursor_pagination_and_cancel
        PASS [   0.020s] (257/288) contextra-text::integration text_erasure_conformance::text_erasure_on_gate_accumulates_without_overwriting_scanner_scope
        PASS [   0.134s] (258/288) contextra-text::integration tail_search::suche_gleicht_dem_flachen_scan
        PASS [   0.019s] (259/288) contextra-text::integration text_scanner_purger_tests::test_collection_wide_fast_purge
        PASS [   0.017s] (260/288) contextra-text::integration text_scanner_purger_tests::test_sabotage_unpurged_residual_detected
        PASS [   0.019s] (261/288) contextra-text::integration text_scanner_purger_tests::test_concurrency_purge_and_read
        PASS [   0.019s] (262/288) contextra-text::integration text_scanner_purger_tests::test_purge_and_bm25_score_equivalence
        PASS [   0.017s] (263/288) contextra-text::integration text_scanner_purger_tests::test_scanner_positive_control_execution
        PASS [   0.017s] (264/288) contextra-text::integration text_scanner_purger_tests::test_unique_term_dictionary_purge
        PASS [   0.019s] (265/288) contextra-text::integration text_scanner_purger_tests::test_scanner_detects_unpurged_residual
        PASS [   0.019s] (266/288) contextra-text::integration text_search_at_wrappers::test_bm25_scorer_search_at_snapshot_isolation
        PASS [   0.251s] (267/288) contextra-text::integration tail_search::statistik_stammt_nur_aus_allowed
        PASS [   0.021s] (268/288) contextra-text::integration text_search_at_wrappers::test_german_index_compound_term_search_at
        PASS [   0.021s] (269/288) contextra-text::integration text_search_at_wrappers::test_german_index_search_at_snapshot_isolation
        PASS [   0.019s] (270/288) contextra-text::integration tombstone_read_your_writes::proof_deleted_doc_not_in_search_results
        PASS [   0.017s] (271/288) contextra-text::integration tombstone_update::test_bm25_correct_after_tombstone_update
        PASS [   0.021s] (272/288) contextra-text::integration text_search_at_wrappers::test_wrappers_search_at_edge_cases
        PASS [   0.022s] (273/288) contextra-text::integration tombstone_read_your_writes::proof_tombstone_snapshot_isolation
        PASS [   0.018s] (274/288) contextra-text::integration tombstone_update::test_tombstone_update_no_eager_delete
        PASS [   0.018s] (275/288) contextra-text::integration tombstone_update::test_multiple_updates_single_tombstone
        PASS [   0.018s] (276/288) contextra-text::integration wand_differential::test_wand_bytes_deadline_stride_64_and_corrupt_err
        PASS [   0.022s] (277/288) contextra-text::integration wand_differential::test_wand_edge_cases_deterministic
        PASS [   0.018s] (278/288) contextra-text::integration wand_tie_break_threshold::test_wand_tie_break_at_threshold_boundary
        PASS [   0.026s] (279/288) contextra-text::integration wand_differential::test_wand_bytes_differential_multiblock_and_allowed
        PASS [   0.018s] (280/288) contextra-text::integration write_amplification::test_first_insert_io_count
        PASS [   0.021s] (281/288) contextra-text::integration wand_tie_break_threshold::test_wand_tie_break_heterogeneous_scores_threshold_boundary
        PASS [   0.017s] (282/288) contextra-text::integration write_amplification::test_resolve_tombstones_cleanup_count
        PASS [   0.016s] (283/288) contextra-text::integration write_amplification::test_tombstone_update_io_count
        PASS [   0.108s] (284/288) contextra-text::integration wand_differential::prop_wand_differential_randomized_corpus
        PASS [  10.265s] (285/288) contextra-text tokenizer::tests::test_prop_high_density_multibyte_never_panics
        PASS [  10.612s] (286/288) contextra-text inverted::tests::tx_tests::test_staged_stats_limit_exceeded
        PASS [  10.830s] (287/288) contextra-text inverted::tests::search_tests::test_high_frequency_term_resident_matches_cold

# [THERMAL] Pause bei 85.4 C >= 85.0 C

# [THERMAL] Fortgesetzt bei 75.5 C nach 6 s
        PASS [  17.858s] (288/288) contextra-text::integration alloc_profiler::alloc_budget_gate
────────────
     Summary [  18.267s] 288 tests run: 287 passed, 1 failed, 1 skipped
        FAIL [   0.012s] (234/288) contextra-text::integration proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len
error: test run failed
```

## `stress__text__t1_5` - FAIL

288 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.012s] (118/288) contextra-text tokenizer::tests::test_tokenizer_filters_stopwords
        PASS [   0.012s] (119/288) contextra-text tokenizer::tests::test_tokenizer_handles_unicode
        PASS [   0.014s] (120/288) contextra-text tokenizer::tests::test_tokenizer_multibyte_slicing_boundaries
        PASS [   0.137s] (121/288) contextra-text tokenizer::tests::test_tokenizer_never_panics
        PASS [   0.015s] (122/288) contextra-text tokenizer::tests::test_tokenizers_panic_free_edge_cases
        PASS [   0.014s] (123/288) contextra-text tokenizer::tests::test_trie_caching_performance_bug_txt_002
        PASS [   0.014s] (124/288) contextra-text tokenizer::tests::test_try_new_constructors_succeed
        PASS [   0.014s] (125/288) contextra-text tokenizer::tests::test_umlaut_url_und_utf8_truncate_ohne_panic
        PASS [   0.014s] (126/288) contextra-text tokenizer::tests::test_url_email_protection_bug_txt_001
        PASS [   0.063s] (127/288) contextra-text wand::tests::test_block_max_wand_equivalence_and_pruning_performance
        PASS [   0.011s] (128/288) contextra-text wire::tests::beschaedigte_daten_sind_fehler
        PASS [   0.011s] (129/288) contextra-text wire::tests::golden_bytes_bleiben_lesbar_und_stabil
        PASS [   2.309s] (130/288) contextra-text::integration alloc_profiler::alloc_budget_gate
        PASS [   0.056s] (131/288) contextra-text::integration analyzer_golden::analyse_ist_stabil
        PASS [   0.013s] (132/288) contextra-text::integration analyzer_golden::anfrage_ist_dedupliziert_und_nach_bytes_sortiert
        PASS [   0.011s] (133/288) contextra-text::integration analyzer_golden::fingerprint_ist_festgehalten
        PASS [   0.011s] (134/288) contextra-text::integration analyzer_golden::fingerprint_reagiert_auf_jeden_eingang
        PASS [   0.052s] (135/288) contextra-text::integration analyzer_golden::geschuetzte_fachbegriffe_ueberleben_den_stoppwortfilter
        PASS [   0.013s] (136/288) contextra-text::integration analyzer_golden::gewoehnliche_woerter_sind_keine_kennung
        PASS [   0.011s] (137/288) contextra-text::integration analyzer_golden::kennung_bleibt_als_ganzes_token
        PASS [   0.013s] (138/288) contextra-text::integration analyzer_golden::kennungen_bleiben_ganz_und_in_teilen
        PASS [   0.015s] (139/288) contextra-text::integration analyzer_golden::komposita_golden_liste_und_abweichungen
        PASS [   0.013s] (140/288) contextra-text::integration analyzer_golden::komposita_haben_inkrement_null
        PASS [   0.013s] (141/288) contextra-text::integration analyzer_golden::kurze_teile_werden_nicht_indiziert
        PASS [   0.013s] (142/288) contextra-text::integration analyzer_golden::nur_die_gefaltete_form_wird_emittiert
        PASS [   0.013s] (143/288) contextra-text::integration analyzer_golden::paragraphenangabe_ganz_und_in_teilen
        PASS [   0.013s] (144/288) contextra-text::integration analyzer_golden::pflichtbegriffe_teilen_einen_term_mit_dem_dokument
        PASS [   0.013s] (145/288) contextra-text::integration analyzer_golden::segmentgrenze_wird_in_splitter_limit_hits_gezaehlt
        PASS [   0.013s] (146/288) contextra-text::integration analyzer_golden::sprache_waehlt_die_stoppwortliste
        PASS [   0.013s] (147/288) contextra-text::integration analyzer_golden::tail_entfernen_und_umschluesseln
        PASS [   0.013s] (148/288) contextra-text::integration analyzer_golden::ueberlanges_wort_bleibt_ungeteilt_und_wird_gezaehlt
        PASS [   0.013s] (149/288) contextra-text::integration analyzer_golden::zerlegte_umlaute_werden_wie_zusammengesetzte_gefaltet
        PASS [   0.013s] (150/288) contextra-text::integration analyzer_golden::zu_grosse_eingabe_wird_abgewiesen_statt_abgeschnitten
        PASS [   0.015s] (151/288) contextra-text::integration audit_inspection::inspect_20_compounds
        PASS [   0.014s] (152/288) contextra-text::integration audit_inspection::inspect_umlaut_bimap
        PASS [   0.021s] (153/288) contextra-text::integration audit_inspection::test_b3_avgdl_consistency_100_insert_50_delete
        PASS [   0.031s] (154/288) contextra-text::integration audit_inspection::test_b5_wand_vs_bruteforce_1000_docs_3_terms
        PASS [   0.013s] (155/288) contextra-text::integration audit_inspection::test_b6_morphology_idempotency_and_proper_nouns
        PASS [   0.019s] (156/288) contextra-text::integration bm25_candidate_stream::test_stream_batching_and_exact_sizes
        PASS [   0.016s] (157/288) contextra-text::integration bm25_candidate_stream::test_stream_deduplication_across_reloads
        PASS [   0.449s] (158/288) contextra-text::integration bm25_candidate_stream::test_stream_depth_limit_max_search_k
        PASS [   0.012s] (159/288) contextra-text::integration bm25_candidate_stream::test_stream_empty_query_and_no_hits
        PASS [   0.021s] (160/288) contextra-text::integration bm25_candidate_stream::test_stream_laziness_measurement
        PASS [   0.020s] (161/288) contextra-text::integration bm25_candidate_stream::test_stream_matches_full_search_ordering
        PASS [   0.014s] (162/288) contextra-text::integration bm25_candidate_stream::test_stream_snapshot_isolation
        PASS [   0.010s] (163/288) contextra-text::integration bm25_edge_cases::test_bm25_avg_doc_len_zero
        PASS [   0.010s] (164/288) contextra-text::integration bm25_edge_cases::test_bm25_b_one
        PASS [   0.011s] (165/288) contextra-text::integration bm25_edge_cases::test_bm25_b_zero
        PASS [   0.011s] (166/288) contextra-text::integration bm25_edge_cases::test_bm25_df_greater_than_n
        PASS [   0.010s] (167/288) contextra-text::integration bm25_edge_cases::test_bm25_df_zero
        PASS [   0.011s] (168/288) contextra-text::integration bm25_edge_cases::test_bm25_doc_len_zero
        PASS [   0.010s] (169/288) contextra-text::integration bm25_edge_cases::test_bm25_k1_zero
        PASS [   0.011s] (170/288) contextra-text::integration bm25_edge_cases::test_bm25_n_zero
        PASS [   0.011s] (171/288) contextra-text::integration bm25_edge_cases::test_bm25_tf_u32_max
        PASS [   0.010s] (172/288) contextra-text::integration bm25_edge_cases::test_bm25_tf_zero
        PASS [   0.011s] (173/288) contextra-text::integration bm25_reference_values::test_bm25_known_reference_value
        PASS [   0.011s] (174/288) contextra-text::integration bm25_reference_values::test_bm25_reference_table
        PASS [   0.011s] (175/288) contextra-text::integration bm25_reference_values::test_bm25f_reference_value
        PASS [   0.011s] (176/288) contextra-text::integration bm25f_field_weighting::test_bm25f_degeneration_exact_match_single_field
        PASS [   0.010s] (177/288) contextra-text::integration bm25f_field_weighting::test_bm25f_struct_integration
        PASS [   0.010s] (178/288) contextra-text::integration bm25f_field_weighting::test_bm25f_title_body_context_prefix_weighting
        PASS [   0.011s] (179/288) contextra-text::integration bm25f_field_weighting::test_bm25f_zero_panic_extreme_inputs
        PASS [   0.010s] (180/288) contextra-text::integration bm25f_field_weighting::test_bm25f_zero_weights_or_frequencies_return_zero
        PASS [   0.012s] (181/288) contextra-text::integration concurrent_metadata::test_concurrent_upserts_no_panic
        PASS [   0.012s] (182/288) contextra-text::integration concurrent_metadata::test_concurrent_upserts_stats_eventual_count
        PASS [   0.013s] (183/288) contextra-text::integration concurrent_metadata::test_sequential_large_batch_stats_correct
        PASS [   0.012s] (184/288) contextra-text::integration corrupt_blobs::corrupt_batch_posting_list_fails_search
        PASS [   0.012s] (185/288) contextra-text::integration corrupt_blobs::corrupt_forward_index_fails_delete_without_removing_anything
        PASS [   0.012s] (186/288) contextra-text::integration corrupt_blobs::tombstones_count_in_namespace_containing_zero
        PASS [   0.051s] (187/288) contextra-text::integration domain_compound_integration::test_legal_compounds_decomposition_at_least_20_cases
        PASS [   0.051s] (188/288) contextra-text::integration domain_compound_integration::test_medical_compounds_decomposition_at_least_20_cases
        PASS [   0.051s] (189/288) contextra-text::integration domain_compound_integration::test_protected_terms_are_not_decomposed
        PASS [   0.051s] (190/288) contextra-text::integration domain_vocab_quality::test_compound_splitter_before_after_domain_expansion_comparison
        PASS [   0.013s] (191/288) contextra-text::integration domain_vocab_quality::test_compound_splitter_sample_decomp
        PASS [   0.014s] (192/288) contextra-text::integration domain_vocab_quality::test_domain_vocabulary_cold_start_loading_performance
        PASS [   0.016s] (193/288) contextra-text::integration domain_vocab_quality::test_domain_vocabulary_sample_term_recognition
        PASS [   0.014s] (194/288) contextra-text::integration domain_vocab_quality::test_minimum_list_sizes
        PASS [   0.027s] (195/288) contextra-text::integration domain_vocab_quality::test_no_duplicates_and_valid_formatting
        PASS [   0.012s] (196/288) contextra-text::integration domain_vocab_quality::test_no_empty_lines_in_raw_data_blocks
        PASS [   0.015s] (197/288) contextra-text::integration domain_vocab_quality::test_stems_and_protected_terms_disjoint
        PASS [   0.018s] (198/288) contextra-text::integration domain_vocab_quality::test_umlaut_normalization_consistency
        PASS [   0.012s] (199/288) contextra-text::integration fault_injection_limits_test::test_inspect_key_lifecycle
        PASS [   0.010s] (200/288) contextra-text::integration fault_injection_limits_test::test_invalid_utf8_payload_returns_error
        PASS [   0.021s] (201/288) contextra-text::integration fault_injection_limits_test::test_oversized_payload_returns_capacity_exceeded
        PASS [   0.021s] (202/288) contextra-text::integration fault_injection_limits_test::test_oversized_query_returns_capacity_exceeded
        PASS [   0.015s] (203/288) contextra-text::integration index_purge_proptests::prop_compound_splitter_hyphenated_never_panic
        PASS [   0.016s] (204/288) contextra-text::integration index_purge_proptests::prop_compound_splitter_umlauts_and_sz_never_panic
        PASS [   0.018s] (205/288) contextra-text::integration index_purge_proptests::prop_tokenizer_case_and_normalization_determinism
        PASS [   0.012s] (206/288) contextra-text::integration index_purge_proptests::test_collection_purge_report_and_reloaded_search
        PASS [   0.011s] (207/288) contextra-text::integration index_purge_proptests::test_compile_protected_regex_valid_pattern
        PASS [   0.013s] (208/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_empty_and_short
        PASS [   0.013s] (209/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_exact_128_bytes
        PASS [   0.013s] (210/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_german_umlauts_and_sz
        PASS [   0.013s] (211/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_hyphenated_words
        PASS [   0.014s] (212/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_extend_vocabulary
        PASS [   0.013s] (213/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_language_code
        PASS [   0.013s] (214/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_with_min_length_boundaries
        PASS [   0.012s] (215/288) contextra-text::integration index_purge_proptests::test_index_purge_search_never_returns_purged_doc
        PASS [   0.012s] (216/288) contextra-text::integration index_purge_proptests::test_purge_search_non_retrieval_after_reload
        PASS [   0.014s] (217/288) contextra-text::integration index_purge_proptests::test_tokenizer_try_new_and_default
        PASS [   0.013s] (218/288) contextra-text::integration kennung_suche::ganze_kennung_findet_ihr_dokument
        PASS [   0.013s] (219/288) contextra-text::integration kennung_suche::gewoehnlicher_text_trifft_keine_kennung
        PASS [   0.013s] (220/288) contextra-text::integration kennung_suche::teil_einer_kennung_findet_ihr_dokument
        PASS [   0.071s] (221/288) contextra-text::integration pipeline_analyzer_tests::prop_normalization_idempotency_arbitrary_utf8
        PASS [   0.181s] (222/288) contextra-text::integration pipeline_analyzer_tests::prop_pipeline_arbitrary_utf8_never_panics_and_offsets_valid
        PASS [   0.011s] (223/288) contextra-text::integration pipeline_analyzer_tests::test_normalization_idempotency_and_special_cases
        PASS [   0.014s] (224/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_index_query_identity_and_fingerprint
        PASS [   0.012s] (225/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_limits_enforcement
        PASS [   0.014s] (226/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_token_offsets_strictly_on_char_boundaries
        PASS [   0.014s] (227/288) contextra-text::integration pipeline_identity_regression::test_pipeline_identity_point_search_recall
        PASS [   0.014s] (228/288) contextra-text::integration pipeline_identity_regression::test_snapshot_isolation_same_doc_id_update
        PASS [   0.014s] (229/288) contextra-text::integration pipeline_identity_regression::test_transaction_rollback_cleans_entry
        PASS [   0.010s] (230/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_declared_count_exceeds_buffer
        PASS [   0.011s] (231/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_doc_id_overflow
        PASS [   0.010s] (232/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_non_monotonic_deltas_rejected
        PASS [   0.010s] (233/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_trailing_bytes_rejected
        PASS [   0.011s] (234/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_truncated_payload
        PASS [   0.010s] (235/288) contextra-text::integration posting_roundtrip_tests::test_posting_empty_roundtrip
        PASS [   0.011s] (236/288) contextra-text::integration posting_roundtrip_tests::test_posting_single_and_multiblock_roundtrip
        PASS [   0.010s] (237/288) contextra-text::integration posting_roundtrip_tests::test_v2_golden_bytes_are_feature_independent
        PASS [   0.012s] (238/288) contextra-text::integration proptest_bm25_invariants::prop_1_bm25_score_strictly_positive_for_present_terms
        PASS [   0.012s] (239/288) contextra-text::integration proptest_bm25_invariants::prop_2_bm25_score_monotone_increasing_in_tf
        FAIL [   0.013s] (240/288) contextra-text::integration proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len
  stdout ───

    running 1 test
    test proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len ... FAILED

    failures:

    failures:
        proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 159 filtered out; finished in 0.00s

  stderr ───
    proptest: FileFailurePersistence::SourceParallel set, but failed to find lib.rs or main.rs

    thread 'proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len' panicked at crates/contextra-text/tests/proptest_bm25_invariants.rs:210:1:
    Test failed: Expected score(doc_len1=13783) > score(doc_len2=13784), got score1=0.7189131, score2=0.7189131 at crates/contextra-text/tests/proptest_bm25_invariants.rs:282.
    minimal failing input: tf = 7843, doc_len1 = 13783, doc_len_delta = 1, avg_doc_len = 5513.65, df = 1, n_delta = 0
    successes: 0
    local rejects: 0
    global rejects: 0

    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.012s] (241/288) contextra-text::integration proptest_bm25_invariants::prop_4_no_nan_output_for_valid_inputs
        PASS [   0.028s] (242/288) contextra-text::integration proptest_bm25_invariants::prop_5_tombstone_isolation_snapshot_semantics
        PASS [   0.016s] (243/288) contextra-text::integration rca_investigation::test_rca_investigation_full_suite
        PASS [   0.132s] (244/288) contextra-text::integration snapshot_concurrency_test::test_snapshot_concurrent_readers_writers_no_deadlock
        PASS [   0.175s] (245/288) contextra-text::integration snapshot_oracle_proptest::prop_memory_index_matches_oracle
        PASS [   0.080s] (246/288) contextra-text::integration tail_search::anfragespeicher_haengt_nicht_an_der_indexgroesse
        PASS [   0.011s] (247/288) contextra-text::integration tail_search::beschaedigte_listen_sind_corrupt
        PASS [   0.010s] (248/288) contextra-text::integration tail_search::bm25_params_default_entspricht_d156
        PASS [   0.013s] (249/288) contextra-text::integration tail_search::freeze_filtert_nach_sicht
        PASS [   0.013s] (250/288) contextra-text::integration tail_search::gleicher_slot_ist_idempotent_und_konflikte_scheitern
        PASS [   0.013s] (251/288) contextra-text::integration tail_search::k_und_parameter_werden_geprueft
        PASS [   0.013s] (252/288) contextra-text::integration tail_search::limits_greifen_ohne_teilzustand
        PASS [   0.013s] (253/288) contextra-text::integration tail_search::prop_from_decoded_fail_closed_und_rundlauf
        PASS [   0.013s] (254/288) contextra-text::integration tail_search::remap_lehnt_doppelte_ziele_und_max_slots_ab
        PASS [   0.108s] (255/288) contextra-text::integration tail_search::segment_plus_tail_gleicht_einem_tail
        PASS [   0.159s] (256/288) contextra-text::integration tail_search::statistik_stammt_nur_aus_allowed
        PASS [   0.083s] (257/288) contextra-text::integration tail_search::suche_gleicht_dem_flachen_scan
        PASS [   0.011s] (258/288) contextra-text::integration tail_search::tail_ist_send_und_sync
        PASS [   0.013s] (259/288) contextra-text::integration tail_search::text_tail_implementiert_sync_text_index
        PASS [   0.011s] (260/288) contextra-text::integration text_erasure_conformance::defaults_bound_term_commits_and_enable_dictionary_fallback
        PASS [   0.010s] (261/288) contextra-text::integration text_erasure_conformance::erasure_layer_has_no_blocking_executor_path
        PASS [   0.012s] (262/288) contextra-text::integration text_erasure_conformance::text_erasure_cursor_pagination_and_cancel
        PASS [   0.012s] (263/288) contextra-text::integration text_erasure_conformance::text_erasure_on_gate_accumulates_without_overwriting_scanner_scope
        PASS [   0.012s] (264/288) contextra-text::integration text_scanner_purger_tests::test_collection_wide_fast_purge
        PASS [   0.013s] (265/288) contextra-text::integration text_scanner_purger_tests::test_concurrency_purge_and_read
        PASS [   0.013s] (266/288) contextra-text::integration text_scanner_purger_tests::test_purge_and_bm25_score_equivalence
        PASS [   0.012s] (267/288) contextra-text::integration text_scanner_purger_tests::test_sabotage_unpurged_residual_detected
        PASS [   0.012s] (268/288) contextra-text::integration text_scanner_purger_tests::test_scanner_detects_unpurged_residual
        PASS [   0.011s] (269/288) contextra-text::integration text_scanner_purger_tests::test_scanner_positive_control_execution
        PASS [   0.012s] (270/288) contextra-text::integration text_scanner_purger_tests::test_unique_term_dictionary_purge
        PASS [   0.012s] (271/288) contextra-text::integration text_search_at_wrappers::test_bm25_scorer_search_at_snapshot_isolation
        PASS [   0.014s] (272/288) contextra-text::integration text_search_at_wrappers::test_german_index_compound_term_search_at
        PASS [   0.014s] (273/288) contextra-text::integration text_search_at_wrappers::test_german_index_search_at_snapshot_isolation
        PASS [   0.014s] (274/288) contextra-text::integration text_search_at_wrappers::test_wrappers_search_at_edge_cases
        PASS [   0.012s] (275/288) contextra-text::integration tombstone_read_your_writes::proof_deleted_doc_not_in_search_results
        PASS [   0.012s] (276/288) contextra-text::integration tombstone_read_your_writes::proof_tombstone_snapshot_isolation
        PASS [   0.012s] (277/288) contextra-text::integration tombstone_update::test_bm25_correct_after_tombstone_update
        PASS [   0.012s] (278/288) contextra-text::integration tombstone_update::test_multiple_updates_single_tombstone
        PASS [   0.012s] (279/288) contextra-text::integration tombstone_update::test_tombstone_update_no_eager_delete
        PASS [   0.074s] (280/288) contextra-text::integration wand_differential::prop_wand_differential_randomized_corpus
        PASS [   0.011s] (281/288) contextra-text::integration wand_differential::test_wand_bytes_deadline_stride_64_and_corrupt_err
        PASS [   0.016s] (282/288) contextra-text::integration wand_differential::test_wand_bytes_differential_multiblock_and_allowed
        PASS [   0.015s] (283/288) contextra-text::integration wand_differential::test_wand_edge_cases_deterministic
        PASS [   0.012s] (284/288) contextra-text::integration wand_tie_break_threshold::test_wand_tie_break_at_threshold_boundary
        PASS [   0.012s] (285/288) contextra-text::integration wand_tie_break_threshold::test_wand_tie_break_heterogeneous_scores_threshold_boundary
        PASS [   0.012s] (286/288) contextra-text::integration write_amplification::test_first_insert_io_count
        PASS [   0.012s] (287/288) contextra-text::integration write_amplification::test_resolve_tombstones_cleanup_count
        PASS [   0.012s] (288/288) contextra-text::integration write_amplification::test_tombstone_update_io_count
────────────
     Summary [  11.645s] 288 tests run: 287 passed, 1 failed, 1 skipped
        FAIL [   0.013s] (240/288) contextra-text::integration proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len
error: test run failed
```

## `stress__text__t2n_6` - FAIL

288 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.168s] (118/288) contextra-text tokenizer::tests::test_tokenizer_never_panics
        PASS [   0.021s] (119/288) contextra-text tokenizer::tests::test_tokenizers_panic_free_edge_cases
        PASS [   0.017s] (120/288) contextra-text tokenizer::tests::test_trie_caching_performance_bug_txt_002
        PASS [   0.016s] (121/288) contextra-text tokenizer::tests::test_try_new_constructors_succeed
        PASS [   0.017s] (122/288) contextra-text tokenizer::tests::test_umlaut_url_und_utf8_truncate_ohne_panic
        PASS [   0.015s] (123/288) contextra-text tokenizer::tests::test_url_email_protection_bug_txt_001
        PASS [   0.079s] (124/288) contextra-text wand::tests::test_block_max_wand_equivalence_and_pruning_performance
        PASS [   0.015s] (125/288) contextra-text wire::tests::beschaedigte_daten_sind_fehler
        PASS [   0.013s] (126/288) contextra-text wire::tests::golden_bytes_bleiben_lesbar_und_stabil
        PASS [   1.358s] (127/288) contextra-text tokenizer::tests::test_prop_high_density_multibyte_never_panics
        PASS [   1.791s] (128/288) contextra-text inverted::tests::tx_tests::test_staged_stats_limit_exceeded
        PASS [   0.025s] (129/288) contextra-text::integration analyzer_golden::anfrage_ist_dedupliziert_und_nach_bytes_sortiert
        PASS [   0.012s] (130/288) contextra-text::integration analyzer_golden::fingerprint_ist_festgehalten
        PASS [   0.015s] (131/288) contextra-text::integration analyzer_golden::fingerprint_reagiert_auf_jeden_eingang
        PASS [   0.072s] (132/288) contextra-text::integration analyzer_golden::analyse_ist_stabil
        PASS [   1.967s] (133/288) contextra-text inverted::tests::search_tests::test_high_frequency_term_resident_matches_cold
        PASS [   0.013s] (134/288) contextra-text::integration analyzer_golden::gewoehnliche_woerter_sind_keine_kennung
        PASS [   0.012s] (135/288) contextra-text::integration analyzer_golden::kennung_bleibt_als_ganzes_token
        PASS [   0.014s] (136/288) contextra-text::integration analyzer_golden::kennungen_bleiben_ganz_und_in_teilen
        PASS [   0.016s] (137/288) contextra-text::integration analyzer_golden::komposita_golden_liste_und_abweichungen
        PASS [   0.015s] (138/288) contextra-text::integration analyzer_golden::komposita_haben_inkrement_null
        PASS [   0.014s] (139/288) contextra-text::integration analyzer_golden::kurze_teile_werden_nicht_indiziert
        PASS [   0.062s] (140/288) contextra-text::integration analyzer_golden::geschuetzte_fachbegriffe_ueberleben_den_stoppwortfilter
        PASS [   0.015s] (141/288) contextra-text::integration analyzer_golden::nur_die_gefaltete_form_wird_emittiert
        PASS [   0.014s] (142/288) contextra-text::integration analyzer_golden::paragraphenangabe_ganz_und_in_teilen
        PASS [   0.014s] (143/288) contextra-text::integration analyzer_golden::segmentgrenze_wird_in_splitter_limit_hits_gezaehlt
        PASS [   0.015s] (144/288) contextra-text::integration analyzer_golden::pflichtbegriffe_teilen_einen_term_mit_dem_dokument
        PASS [   0.015s] (145/288) contextra-text::integration analyzer_golden::sprache_waehlt_die_stoppwortliste
        PASS [   0.013s] (146/288) contextra-text::integration analyzer_golden::ueberlanges_wort_bleibt_ungeteilt_und_wird_gezaehlt
        PASS [   0.014s] (147/288) contextra-text::integration analyzer_golden::tail_entfernen_und_umschluesseln
        PASS [   0.014s] (148/288) contextra-text::integration analyzer_golden::zerlegte_umlaute_werden_wie_zusammengesetzte_gefaltet
        PASS [   0.013s] (149/288) contextra-text::integration analyzer_golden::zu_grosse_eingabe_wird_abgewiesen_statt_abgeschnitten
        PASS [   0.016s] (150/288) contextra-text::integration audit_inspection::inspect_20_compounds
        PASS [   0.015s] (151/288) contextra-text::integration audit_inspection::inspect_umlaut_bimap
        PASS [   0.022s] (152/288) contextra-text::integration audit_inspection::test_b3_avgdl_consistency_100_insert_50_delete
        PASS [   0.014s] (153/288) contextra-text::integration audit_inspection::test_b6_morphology_idempotency_and_proper_nouns
        PASS [   0.036s] (154/288) contextra-text::integration audit_inspection::test_b5_wand_vs_bruteforce_1000_docs_3_terms
        PASS [   0.021s] (155/288) contextra-text::integration bm25_candidate_stream::test_stream_batching_and_exact_sizes
        PASS [   0.017s] (156/288) contextra-text::integration bm25_candidate_stream::test_stream_deduplication_across_reloads
        PASS [   0.014s] (157/288) contextra-text::integration bm25_candidate_stream::test_stream_empty_query_and_no_hits
        PASS [   0.024s] (158/288) contextra-text::integration bm25_candidate_stream::test_stream_laziness_measurement
        PASS [   0.022s] (159/288) contextra-text::integration bm25_candidate_stream::test_stream_matches_full_search_ordering
        PASS [   0.016s] (160/288) contextra-text::integration bm25_candidate_stream::test_stream_snapshot_isolation
        PASS [   0.012s] (161/288) contextra-text::integration bm25_edge_cases::test_bm25_avg_doc_len_zero
        PASS [   0.011s] (162/288) contextra-text::integration bm25_edge_cases::test_bm25_b_one
        PASS [   0.012s] (163/288) contextra-text::integration bm25_edge_cases::test_bm25_b_zero
        PASS [   0.012s] (164/288) contextra-text::integration bm25_edge_cases::test_bm25_df_greater_than_n
        PASS [   0.011s] (165/288) contextra-text::integration bm25_edge_cases::test_bm25_df_zero
        PASS [   0.012s] (166/288) contextra-text::integration bm25_edge_cases::test_bm25_doc_len_zero
        PASS [   0.012s] (167/288) contextra-text::integration bm25_edge_cases::test_bm25_k1_zero
        PASS [   0.013s] (168/288) contextra-text::integration bm25_edge_cases::test_bm25_n_zero
        PASS [   0.013s] (169/288) contextra-text::integration bm25_edge_cases::test_bm25_tf_u32_max
        PASS [   0.011s] (170/288) contextra-text::integration bm25_edge_cases::test_bm25_tf_zero
        PASS [   0.012s] (171/288) contextra-text::integration bm25_reference_values::test_bm25_known_reference_value
        PASS [   0.012s] (172/288) contextra-text::integration bm25_reference_values::test_bm25_reference_table
        PASS [   0.012s] (173/288) contextra-text::integration bm25_reference_values::test_bm25f_reference_value
        PASS [   0.013s] (174/288) contextra-text::integration bm25f_field_weighting::test_bm25f_degeneration_exact_match_single_field
        PASS [   0.012s] (175/288) contextra-text::integration bm25f_field_weighting::test_bm25f_struct_integration
        PASS [   0.012s] (176/288) contextra-text::integration bm25f_field_weighting::test_bm25f_title_body_context_prefix_weighting
        PASS [   0.012s] (177/288) contextra-text::integration bm25f_field_weighting::test_bm25f_zero_panic_extreme_inputs
        PASS [   0.011s] (178/288) contextra-text::integration bm25f_field_weighting::test_bm25f_zero_weights_or_frequencies_return_zero
        PASS [   0.013s] (179/288) contextra-text::integration concurrent_metadata::test_concurrent_upserts_no_panic
        PASS [   0.014s] (180/288) contextra-text::integration concurrent_metadata::test_concurrent_upserts_stats_eventual_count
        PASS [   0.014s] (181/288) contextra-text::integration concurrent_metadata::test_sequential_large_batch_stats_correct
        PASS [   0.013s] (182/288) contextra-text::integration corrupt_blobs::corrupt_batch_posting_list_fails_search
        PASS [   0.014s] (183/288) contextra-text::integration corrupt_blobs::corrupt_forward_index_fails_delete_without_removing_anything
        PASS [   0.014s] (184/288) contextra-text::integration corrupt_blobs::tombstones_count_in_namespace_containing_zero
        PASS [   0.059s] (185/288) contextra-text::integration domain_compound_integration::test_legal_compounds_decomposition_at_least_20_cases
        PASS [   0.062s] (186/288) contextra-text::integration domain_compound_integration::test_medical_compounds_decomposition_at_least_20_cases
        PASS [   0.061s] (187/288) contextra-text::integration domain_compound_integration::test_protected_terms_are_not_decomposed
        PASS [   0.059s] (188/288) contextra-text::integration domain_vocab_quality::test_compound_splitter_before_after_domain_expansion_comparison
        PASS [   0.014s] (189/288) contextra-text::integration domain_vocab_quality::test_compound_splitter_sample_decomp
        PASS [   0.016s] (190/288) contextra-text::integration domain_vocab_quality::test_domain_vocabulary_cold_start_loading_performance
        PASS [   0.016s] (191/288) contextra-text::integration domain_vocab_quality::test_domain_vocabulary_sample_term_recognition
        PASS [   0.016s] (192/288) contextra-text::integration domain_vocab_quality::test_minimum_list_sizes
        PASS [   0.014s] (193/288) contextra-text::integration domain_vocab_quality::test_no_empty_lines_in_raw_data_blocks
        PASS [   0.029s] (194/288) contextra-text::integration domain_vocab_quality::test_no_duplicates_and_valid_formatting
        PASS [   0.017s] (195/288) contextra-text::integration domain_vocab_quality::test_stems_and_protected_terms_disjoint
        PASS [   0.019s] (196/288) contextra-text::integration domain_vocab_quality::test_umlaut_normalization_consistency
        PASS [   0.013s] (197/288) contextra-text::integration fault_injection_limits_test::test_inspect_key_lifecycle
        PASS [   0.012s] (198/288) contextra-text::integration fault_injection_limits_test::test_invalid_utf8_payload_returns_error
        PASS [   0.023s] (199/288) contextra-text::integration fault_injection_limits_test::test_oversized_payload_returns_capacity_exceeded
        PASS [   0.024s] (200/288) contextra-text::integration fault_injection_limits_test::test_oversized_query_returns_capacity_exceeded
        PASS [   0.017s] (201/288) contextra-text::integration index_purge_proptests::prop_compound_splitter_hyphenated_never_panic
        PASS [   0.018s] (202/288) contextra-text::integration index_purge_proptests::prop_compound_splitter_umlauts_and_sz_never_panic
        PASS [   0.018s] (203/288) contextra-text::integration index_purge_proptests::prop_tokenizer_case_and_normalization_determinism
        PASS [   0.013s] (204/288) contextra-text::integration index_purge_proptests::test_collection_purge_report_and_reloaded_search
        PASS [   0.012s] (205/288) contextra-text::integration index_purge_proptests::test_compile_protected_regex_valid_pattern
        PASS [   0.014s] (206/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_empty_and_short
        PASS [   0.013s] (207/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_exact_128_bytes
        PASS [   0.015s] (208/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_german_umlauts_and_sz
        PASS [   0.013s] (209/288) contextra-text::integration index_purge_proptests::test_compound_splitter_edge_case_hyphenated_words
        PASS [   0.015s] (210/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_extend_vocabulary
        PASS [   0.014s] (211/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_language_code
        PASS [   0.015s] (212/288) contextra-text::integration index_purge_proptests::test_german_compound_splitter_with_min_length_boundaries
        PASS [   0.014s] (213/288) contextra-text::integration index_purge_proptests::test_index_purge_search_never_returns_purged_doc
        PASS [   0.014s] (214/288) contextra-text::integration index_purge_proptests::test_purge_search_non_retrieval_after_reload
        PASS [   0.015s] (215/288) contextra-text::integration index_purge_proptests::test_tokenizer_try_new_and_default
        PASS [   0.015s] (216/288) contextra-text::integration kennung_suche::ganze_kennung_findet_ihr_dokument
        PASS [   0.015s] (217/288) contextra-text::integration kennung_suche::gewoehnlicher_text_trifft_keine_kennung
        PASS [   0.015s] (218/288) contextra-text::integration kennung_suche::teil_einer_kennung_findet_ihr_dokument
        PASS [   0.076s] (219/288) contextra-text::integration pipeline_analyzer_tests::prop_normalization_idempotency_arbitrary_utf8
        PASS [   0.011s] (220/288) contextra-text::integration pipeline_analyzer_tests::test_normalization_idempotency_and_special_cases
        PASS [   0.016s] (221/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_index_query_identity_and_fingerprint
        PASS [   0.013s] (222/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_limits_enforcement
        PASS [   0.015s] (223/288) contextra-text::integration pipeline_analyzer_tests::test_pipeline_token_offsets_strictly_on_char_boundaries
        PASS [   0.016s] (224/288) contextra-text::integration pipeline_identity_regression::test_pipeline_identity_point_search_recall
        PASS [   0.015s] (225/288) contextra-text::integration pipeline_identity_regression::test_snapshot_isolation_same_doc_id_update
        PASS [   0.016s] (226/288) contextra-text::integration pipeline_identity_regression::test_transaction_rollback_cleans_entry
        PASS [   0.736s] (227/288) contextra-text::integration bm25_candidate_stream::test_stream_depth_limit_max_search_k
        PASS [   0.012s] (228/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_declared_count_exceeds_buffer
        PASS [   0.011s] (229/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_doc_id_overflow
        PASS [   0.192s] (230/288) contextra-text::integration pipeline_analyzer_tests::prop_pipeline_arbitrary_utf8_never_panics_and_offsets_valid
        PASS [   0.011s] (231/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_non_monotonic_deltas_rejected
        PASS [   0.011s] (232/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_trailing_bytes_rejected
        PASS [   0.011s] (233/288) contextra-text::integration posting_roundtrip_tests::test_posting_empty_roundtrip
        PASS [   0.012s] (234/288) contextra-text::integration posting_roundtrip_tests::test_posting_defensive_truncated_payload
        PASS [   0.012s] (235/288) contextra-text::integration posting_roundtrip_tests::test_posting_single_and_multiblock_roundtrip
        PASS [   0.012s] (236/288) contextra-text::integration posting_roundtrip_tests::test_v2_golden_bytes_are_feature_independent
        PASS [   0.013s] (237/288) contextra-text::integration proptest_bm25_invariants::prop_1_bm25_score_strictly_positive_for_present_terms
        PASS [   0.013s] (238/288) contextra-text::integration proptest_bm25_invariants::prop_2_bm25_score_monotone_increasing_in_tf
        FAIL [   0.013s] (239/288) contextra-text::integration proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len
  stdout ───

    running 1 test
    test proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len ... FAILED

    failures:

    failures:
        proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 159 filtered out; finished in 0.00s

  stderr ───
    proptest: FileFailurePersistence::SourceParallel set, but failed to find lib.rs or main.rs

    thread 'proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len' panicked at crates/contextra-text/tests/proptest_bm25_invariants.rs:210:1:
    Test failed: Expected score(doc_len1=13783) > score(doc_len2=13784), got score1=0.7189131, score2=0.7189131 at crates/contextra-text/tests/proptest_bm25_invariants.rs:282.
    minimal failing input: tf = 7843, doc_len1 = 13783, doc_len_delta = 1, avg_doc_len = 5513.65, df = 1, n_delta = 0
    successes: 0
    local rejects: 0
    global rejects: 0

    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.013s] (240/288) contextra-text::integration proptest_bm25_invariants::prop_4_no_nan_output_for_valid_inputs
        PASS [   0.019s] (241/288) contextra-text::integration rca_investigation::test_rca_investigation_full_suite
        PASS [   0.032s] (242/288) contextra-text::integration proptest_bm25_invariants::prop_5_tombstone_isolation_snapshot_semantics
        PASS [   0.134s] (243/288) contextra-text::integration snapshot_concurrency_test::test_snapshot_concurrent_readers_writers_no_deadlock
        PASS [   0.115s] (244/288) contextra-text::integration tail_search::anfragespeicher_haengt_nicht_an_der_indexgroesse
        PASS [   0.011s] (245/288) contextra-text::integration tail_search::beschaedigte_listen_sind_corrupt
        PASS [   0.012s] (246/288) contextra-text::integration tail_search::bm25_params_default_entspricht_d156
        PASS [   0.014s] (247/288) contextra-text::integration tail_search::freeze_filtert_nach_sicht
        PASS [   0.013s] (248/288) contextra-text::integration tail_search::gleicher_slot_ist_idempotent_und_konflikte_scheitern
        PASS [   0.014s] (249/288) contextra-text::integration tail_search::k_und_parameter_werden_geprueft
        PASS [   0.015s] (250/288) contextra-text::integration tail_search::limits_greifen_ohne_teilzustand
        PASS [   0.014s] (251/288) contextra-text::integration tail_search::prop_from_decoded_fail_closed_und_rundlauf
        PASS [   0.015s] (252/288) contextra-text::integration tail_search::remap_lehnt_doppelte_ziele_und_max_slots_ab
        PASS [   0.220s] (253/288) contextra-text::integration snapshot_oracle_proptest::prop_memory_index_matches_oracle
        PASS [   0.119s] (254/288) contextra-text::integration tail_search::segment_plus_tail_gleicht_einem_tail
        PASS [   0.011s] (255/288) contextra-text::integration tail_search::tail_ist_send_und_sync
        PASS [   0.082s] (256/288) contextra-text::integration tail_search::suche_gleicht_dem_flachen_scan
        PASS [   0.014s] (257/288) contextra-text::integration tail_search::text_tail_implementiert_sync_text_index
        PASS [   0.013s] (258/288) contextra-text::integration text_erasure_conformance::defaults_bound_term_commits_and_enable_dictionary_fallback
        PASS [   0.011s] (259/288) contextra-text::integration text_erasure_conformance::erasure_layer_has_no_blocking_executor_path
        PASS [   0.012s] (260/288) contextra-text::integration text_erasure_conformance::text_erasure_cursor_pagination_and_cancel
        PASS [   0.014s] (261/288) contextra-text::integration text_erasure_conformance::text_erasure_on_gate_accumulates_without_overwriting_scanner_scope
        PASS [   0.013s] (262/288) contextra-text::integration text_scanner_purger_tests::test_collection_wide_fast_purge
        PASS [   0.015s] (263/288) contextra-text::integration text_scanner_purger_tests::test_concurrency_purge_and_read
        PASS [   0.015s] (264/288) contextra-text::integration text_scanner_purger_tests::test_purge_and_bm25_score_equivalence
        PASS [   0.179s] (265/288) contextra-text::integration tail_search::statistik_stammt_nur_aus_allowed
        PASS [   0.015s] (266/288) contextra-text::integration text_scanner_purger_tests::test_sabotage_unpurged_residual_detected
        PASS [   0.015s] (267/288) contextra-text::integration text_scanner_purger_tests::test_scanner_detects_unpurged_residual
        PASS [   0.015s] (268/288) contextra-text::integration text_scanner_purger_tests::test_scanner_positive_control_execution
        PASS [   0.012s] (269/288) contextra-text::integration text_search_at_wrappers::test_bm25_scorer_search_at_snapshot_isolation
        PASS [   0.013s] (270/288) contextra-text::integration text_scanner_purger_tests::test_unique_term_dictionary_purge
        PASS [   0.015s] (271/288) contextra-text::integration text_search_at_wrappers::test_german_index_compound_term_search_at
        PASS [   0.016s] (272/288) contextra-text::integration text_search_at_wrappers::test_wrappers_search_at_edge_cases
        PASS [   0.016s] (273/288) contextra-text::integration text_search_at_wrappers::test_german_index_search_at_snapshot_isolation
        PASS [   0.014s] (274/288) contextra-text::integration tombstone_read_your_writes::proof_deleted_doc_not_in_search_results
        PASS [   0.013s] (275/288) contextra-text::integration tombstone_update::test_bm25_correct_after_tombstone_update
        PASS [   0.013s] (276/288) contextra-text::integration tombstone_read_your_writes::proof_tombstone_snapshot_isolation
        PASS [   0.012s] (277/288) contextra-text::integration tombstone_update::test_multiple_updates_single_tombstone
        PASS [   0.012s] (278/288) contextra-text::integration wand_differential::test_wand_bytes_deadline_stride_64_and_corrupt_err
        PASS [   0.014s] (279/288) contextra-text::integration tombstone_update::test_tombstone_update_no_eager_delete
        PASS [   0.015s] (280/288) contextra-text::integration wand_differential::test_wand_edge_cases_deterministic
        PASS [   0.017s] (281/288) contextra-text::integration wand_differential::test_wand_bytes_differential_multiblock_and_allowed
        PASS [   0.013s] (282/288) contextra-text::integration wand_tie_break_threshold::test_wand_tie_break_at_threshold_boundary
        PASS [   0.013s] (283/288) contextra-text::integration wand_tie_break_threshold::test_wand_tie_break_heterogeneous_scores_threshold_boundary
        PASS [   0.013s] (284/288) contextra-text::integration write_amplification::test_first_insert_io_count
        PASS [   0.013s] (285/288) contextra-text::integration write_amplification::test_resolve_tombstones_cleanup_count
        PASS [   0.012s] (286/288) contextra-text::integration write_amplification::test_tombstone_update_io_count
        PASS [   0.080s] (287/288) contextra-text::integration wand_differential::prop_wand_differential_randomized_corpus
        PASS [   2.742s] (288/288) contextra-text::integration alloc_profiler::alloc_budget_gate
────────────
     Summary [   4.013s] 288 tests run: 287 passed, 1 failed, 1 skipped
        FAIL [   0.013s] (239/288) contextra-text::integration proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len
error: test run failed
```

## `stress_build__mcp` - FAIL

Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```
error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
```

## `stress_build__cli` - FAIL

Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```
error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
```

## `stress_build__contextra` - FAIL

Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```
error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
```

## `stress_build__bench` - FAIL

Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```
error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
```

## `stress_build__e2e` - FAIL

Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt

```
error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
```

## `stress_build__storebench` - FAIL

Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
```

## `harness_build` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
```

## `storebench_build` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```
error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
```

## `loom__engine` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError` (0 ok, loom_vis_table)

```
error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
```

## `loom__vector` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError` (0 ok, lib)

```
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `contextra_types::DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `contextra_types::DistanceMetric`
   = note: `contextra_types::DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
error: could not compile `contextra-vector` (lib test) due to 56 previous errors
```

## `san__asan__store` - FAIL

test:core: error: test failed, to rerun pass `-p contextra-store --test core` | error: 1 target failed: (413 ok) 

```
test tenant_scoped_storage::verschachtelte_huellen_praefigieren_zweifach ... ok
test test_wp02_flush_mvcc_bug::test_flush_loses_old_mvcc_versions_bug ... ok
test tmp_file_naming_determinism::test_temp_file_naming_pattern_and_determinism ... ok
test tmpfs_klasse::tmpfs_mit_optin_laesst_sich_oeffnen ... ok
test tmpfs_klasse::tmpfs_wird_ohne_optin_abgelehnt ... ok
test toctou_put_if_absent::proof_put_if_absent_atomicity ... ok
test toctou_put_if_absent::proof_put_if_absent_atomicity_under_contention ... ok
test toctou_put_if_absent::proof_put_if_absent_default_trait_removed ... ok
test toctou_put_if_absent::proof_put_if_absent_sees_uncommitted_staged_write ... ok
test toctou_put_if_absent::proof_trait_default_removed ... ok
test tombstone_scan::test_scan_prefix_all_deleted_returns_empty ... ok
test tombstone_scan::test_scan_prefix_excludes_tombstones ... ok
test tombstone_scan::test_scan_prefix_excludes_tombstones_after_flush ... ok
test v0_red_store::restart_without_rebuild ... ok
test v0_red_store::t_13_restart_equivalence_after_abrupt_drop ... ok
test v0_red_store::t_scan_1_blind_scanner_must_not_mint_valid_witness ... ok
test vfs_sstable_recovery_lifecycle::test_fault_vfs_rename_failure_cleans_up_tmp ... ok
test vfs_sstable_recovery_lifecycle::test_sstable_lifecycle_on_vfs ... ok
test vfs_write_private::ersetzen_haelt_0600_und_hinterlaesst_keine_temp_datei ... ok
test vfs_write_private::private_datei_hat_modus_0600_und_inhalt ... ok
test st_befunde::st14_crash_during_flush_cleanup_keeps_data ... ok
test wal_crash_tail::b08_genulltes_neuestes_segment_jeder_laenge_oeffnet ... ok
test wal_crash_tail::b08_nicht_null_bytes_ohne_header_bleiben_fail_closed ... ok
test wal_crash_tail::b526_buffered_rotation_macht_das_abgeloeste_segment_dauerhaft ... ok
test wal_crash_tail::enospc_beim_anhang_im_vorgefuellten_bereich ... ok
test wal_crash_tail::enospc_beim_wachstum_des_segments ... ok
test wal_header_lost::zeroed_wal_header_with_frames_stays_fail_closed ... ok
test wal_mfw5_v0_red::v0_red_mfw5_ambiguous_tail_quarantines_instead_of_silent_drop ... ok
test wal_mfw5_v0_red::v0_red_mfw5_ambiguous_tail_under_fail_policy_errors ... ok
test wal_mfw5_v0_red::v0_red_mfw5_new_store_writes_mfw5_header ... ok
test wal_repair::repair_wal_kuerzt_abgerissenen_tail_nach_close_und_liefert_open_report ... ok
test wal_repair::repair_wal_lehnt_offene_instanz_mit_already_locked_ab ... ok
test wal_reserve::ohne_platz_fuer_reserve_oeffnet_der_store_read_only ... ok
test wal_reserve::reserve_entsteht_neu_und_writes_laufen_weiter ... ok
test wal_reserve::wal_enospc_mit_reserve_wird_read_only_statt_poisoned ... ok
test wal_sync_wahl::wal_sync_waehlt_nach_dateiwachstum ... ok
test wal_systematic_crash::crash_exactly_at_fsync_after_commit_marker ... ok
test wal_systematic_crash::systematic_crash_at_every_wal_io_point ... ok
test wal_truncate_ordering::proof_concurrent_flush_and_truncate_no_panic ... ok
test wps_erase_segments::erase_document_purges_vector_and_text_segments ... ok
test wps_erase_segments::purge_flush_crash_after_manifest_before_sync_dir ... ok
test wps_erase_segments::purge_flush_crash_after_segments_before_manifest ... ok
test wps_erase_segments::seg_crash_between_manifest_and_unlink_resumes ... ok
test wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes ... FAILED
test wps_erase_segments::seg_crash_between_unlink_and_sync_dir_resumes ... ok
test wps_erase_segments::seg_lease_blocks_unlink_until_released ... ok
test wps_erase_segments::seg_rewrite_bundles_jobs_with_started_purge ... ok
test wps_erase_segments::seg_rewrite_enospc_is_pending_never_sealed ... ok
test wps_erase_segments::t_seg_4_restore_after_erase_equals_replay ... ok
test wps_erase_segments::t_seg_5_restricted_job_keeps_view_after_crash ... ok
test wps_flush_delta::crash_flush_after_manifest_before_sync_dir ... ok
test wps_flush_delta::crash_flush_after_segments_before_manifest ... ok
test wal_crash_tail::b08_crashpunkte_verlieren_nie_bestaetigte_commits has been running for over 60 seconds
test wps_flush_delta::t_flush_1_flush_cost_scales_with_delta has been running for over 60 seconds
test wps_flush_delta::t_flush_1_flush_cost_scales_with_delta ... ok
test wps_flush_delta::t_flush_2_chain_merge_keeps_chain_le_8 ... ok
test wps_segment_lifecycle::t_apply_3_replay_over_budget_flushes_or_errors ... ok
test wps_segment_lifecycle::t_enc_1_encrypted_store_segments_contain_no_plaintext_terms ... ok
test wps_segment_lifecycle::t_gate_1_gated_slot_has_no_payload_in_segment ... ok
test wps_segment_lifecycle::t_gc_1_data_dir_bounded_after_n_flushes ... ok
test wps_segment_lifecycle::t_inv_1_data_dir_inventory_cleans_orphan_derived_files ... ok
test wps_segment_lifecycle::t_inv_1_open_removes_wal_segments_below_checkpoint ... ok
test wps_segment_lifecycle::t_inv_1_open_reports_quarantine_files ... ok
test wps_segment_lifecycle::t_seg_1_reopen_restores_views_from_segments ... ok
test wps_segment_lifecycle::t_seg_2_no_double_apply_after_restore ... ok
test wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error ... FAILED
test wps_wal_hot_path::t_wal_1_one_fsync_per_batch_one_open_per_segment ... ok
test wal_crash_tail::b08_crashpunkte_verlieren_nie_bestaetigte_commits ... ok

failures:

---- erasure_crash_phases::crash_after_purge_before_seal_resumes_erase stdout ----

thread 'erasure_crash_phases::crash_after_purge_before_seal_resumes_erase' (182969) panicked at crates/contextra-store/tests/core/erasure_crash_phases.rs:447:55:
seal: Busy { active: 2 }
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: core::result::unwrap_failed
   3: <core::result::Result<contextra_ports::erasure::SealReceipt, contextra_types::erasure::ErasureError>>::expect
   4: core::erasure_crash_phases::scan_and_seal::{closure#0}
   5: core::erasure_crash_phases::resume_to_completion::{closure#0}
   6: core::erasure_crash_phases::run_crash_case::{closure#0}
   7: core::erasure_crash_phases::crash_after_purge_before_seal_resumes_erase::{closure#0}
   8: <core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>> as core::future::future::Future>::poll
   9: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}::{closure#0}::{closure#0}
  10: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}::{closure#0}
  11: <tokio::runtime::scheduler::current_thread::Context>::enter::<core::task::poll::Poll<()>, <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}::{closure#0}>
  12: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}
  13: <tokio::runtime::scheduler::current_thread::CoreGuard>::enter::<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}
  14: <tokio::runtime::context::scoped::Scoped<tokio::runtime::scheduler::Context>>::set::<<tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}, (alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>)>
  15: tokio::runtime::context::set_scheduler::<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}>::{closure#0}
  16: <std::thread::local::LocalKey<tokio::runtime::context::Context>>::try_with::<tokio::runtime::context::set_scheduler<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}>::{closure#0}, (alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>)>
  17: <std::thread::local::LocalKey<tokio::runtime::context::Context>>::with::<tokio::runtime::context::set_scheduler<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}>::{closure#0}, (alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>)>
  18: tokio::runtime::context::set_scheduler::<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}>
  19: <tokio::runtime::scheduler::current_thread::CoreGuard>::enter::<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>
  20: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  21: <tokio::runtime::scheduler::current_thread::CurrentThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}
  22: tokio::runtime::context::runtime::enter_runtime::<<tokio::runtime::scheduler::current_thread::CurrentThread>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, ()>
  23: <tokio::runtime::scheduler::current_thread::CurrentThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  24: <tokio::runtime::runtime::Runtime>::block_on_inner::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  25: <tokio::runtime::runtime::Runtime>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  26: core::erasure_crash_phases::crash_after_purge_before_seal_resumes_erase
  27: core::erasure_crash_phases::crash_after_purge_before_seal_resumes_erase::{closure#0}
  28: <core::erasure_crash_phases::crash_after_purge_before_seal_resumes_erase::{closure#0} as core::ops::function::FnOnce<()>>::call_once
  29: <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

---- open_preflight_race::veraltete_vorpruefung_ueberspringt_keine_open_inventur stdout ----

thread 'open_preflight_race::veraltete_vorpruefung_ueberspringt_keine_open_inventur' (183493) panicked at crates/contextra-store/tests/core/open_preflight_race.rs:277:5:
Open-Inventur übersprungen (veraltetes Fresh): entfernt=0, Datei noch da=false
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: core::open_preflight_race::veraltete_vorpruefung_ueberspringt_keine_open_inventur::{closure#0}
   3: <core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>> as core::future::future::Future>::poll
   4: <tokio::runtime::park::CachedParkThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}
   5: <tokio::runtime::park::CachedParkThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
   6: <tokio::runtime::context::blocking::BlockingRegionGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
   7: <tokio::runtime::scheduler::multi_thread::MultiThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}
   8: tokio::runtime::context::runtime::enter_runtime::<<tokio::runtime::scheduler::multi_thread::MultiThread>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, ()>
   9: <tokio::runtime::scheduler::multi_thread::MultiThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  10: <tokio::runtime::runtime::Runtime>::block_on_inner::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  11: <tokio::runtime::runtime::Runtime>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  12: core::open_preflight_race::veraltete_vorpruefung_ueberspringt_keine_open_inventur
  13: core::open_preflight_race::veraltete_vorpruefung_ueberspringt_keine_open_inventur::{closure#0}
  14: <core::open_preflight_race::veraltete_vorpruefung_ueberspringt_keine_open_inventur::{closure#0} as core::ops::function::FnOnce<()>>::call_once
  15: <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

---- wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes stdout ----

thread 'wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes' (185541) panicked at crates/contextra-store/tests/core/wps_erase_segments.rs:578:50:
called `Result::unwrap()` on an `Err` value: Busy { active: 2 }
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: core::result::unwrap_failed
   3: core::wps_erase_segments::run_seg_crash_case::{closure#0}
   4: core::wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes::{closure#0}
   5: <core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>> as core::future::future::Future>::poll
   6: <tokio::runtime::park::CachedParkThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}
   7: <tokio::runtime::park::CachedParkThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
   8: <tokio::runtime::context::blocking::BlockingRegionGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
   9: <tokio::runtime::scheduler::multi_thread::MultiThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}
  10: tokio::runtime::context::runtime::enter_runtime::<<tokio::runtime::scheduler::multi_thread::MultiThread>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, ()>
  11: <tokio::runtime::scheduler::multi_thread::MultiThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  12: <tokio::runtime::runtime::Runtime>::block_on_inner::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  13: <tokio::runtime::runtime::Runtime>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  14: core::wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes
  15: core::wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes::{closure#0}
  16: <core::wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes::{closure#0} as core::ops::function::FnOnce<()>>::call_once
  17: <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

---- wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error stdout ----

thread 'wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error' (187062) panicked at crates/contextra-store/tests/core/wps_segment_lifecycle.rs:602:5:
T-SEG-3: erwartet SegmentCorrupt, erhalten None
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: core::wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error::{closure#0}
   3: <core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>> as core::future::future::Future>::poll
   4: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}::{closure#0}::{closure#0}
   5: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}::{closure#0}
   6: <tokio::runtime::scheduler::current_thread::Context>::enter::<core::task::poll::Poll<()>, <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}::{closure#0}>
   7: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}
   8: <tokio::runtime::scheduler::current_thread::CoreGuard>::enter::<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}
   9: <tokio::runtime::context::scoped::Scoped<tokio::runtime::scheduler::Context>>::set::<<tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}, (alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>)>
  10: tokio::runtime::context::set_scheduler::<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}>::{closure#0}
  11: <std::thread::local::LocalKey<tokio::runtime::context::Context>>::try_with::<tokio::runtime::context::set_scheduler<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}>::{closure#0}, (alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>)>
  12: <std::thread::local::LocalKey<tokio::runtime::context::Context>>::with::<tokio::runtime::context::set_scheduler<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}>::{closure#0}, (alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>)>
  13: tokio::runtime::context::set_scheduler::<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}>
  14: <tokio::runtime::scheduler::current_thread::CoreGuard>::enter::<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>
  15: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  16: <tokio::runtime::scheduler::current_thread::CurrentThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}
  17: tokio::runtime::context::runtime::enter_runtime::<<tokio::runtime::scheduler::current_thread::CurrentThread>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, ()>
  18: <tokio::runtime::scheduler::current_thread::CurrentThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  19: <tokio::runtime::runtime::Runtime>::block_on_inner::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  20: <tokio::runtime::runtime::Runtime>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  21: core::wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error
  22: core::wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error::{closure#0}
  23: <core::wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error::{closure#0} as core::ops::function::FnOnce<()>>::call_once
  24: <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.


failures:
    erasure_crash_phases::crash_after_purge_before_seal_resumes_erase
    open_preflight_race::veraltete_vorpruefung_ueberspringt_keine_open_inventur
    wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes
    wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error

test result: FAILED. 410 passed; 4 failed; 7 ignored; 0 measured; 0 filtered out; finished in 1017.62s

error: test failed, to rerun pass `-p contextra-store --test core`
error: 1 target failed:
    `-p contextra-store --test core`
```

## `san__asan__vector` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError` 

```
error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
```

## `san__tsan__engine` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError` 

```

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
```

## `san__tsan__vector` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError` 

```
error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
```

## `fuzz__ingest__fuzz_safe_xml` - FAIL

error[E0433]: cannot find module or crate `quick_xml` in this scope | error: could not compile `contextra-ingest-fuzz` (bin "fuzz_safe_xml") due to 1 previous error

```
$ cargo +nightly fuzz run fuzz_safe_xml -- -max_total_time=45 -rss_limit_mb=2048
# cwd=<REPO>/crates/contextra-ingest wiederholungen=1 timeout=1845s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261221T042123Z-130c497d9/tmp

   Compiling contextra-ingest-fuzz v0.1.0 (<REPO>/crates/contextra-ingest/fuzz)
error[E0433]: cannot find module or crate `quick_xml` in this scope
  --> fuzz_targets/fuzz_safe_xml.rs:17:28
   |
17 |         if matches!(event, quick_xml::events::Event::Eof) {
   |                            ^^^^^^^^^ use of unresolved module or unlinked crate `quick_xml`
   |
   = help: if you wanted to use a crate named `quick_xml`, use `cargo add quick_xml` to add it to your `Cargo.toml`

For more information about this error, try `rustc --explain E0433`.
error: could not compile `contextra-ingest-fuzz` (bin "fuzz_safe_xml") due to 1 previous error
Error: failed to build fuzz script: ASAN_OPTIONS="detect_odr_violation=0" RUSTFLAGS=" -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares --cfg fuzzing -Cllvm-args=-simplifycfg-branch-fold-threshold=0 -Zsanitizer=address -Cllvm-args=-sanitizer-coverage-stack-depth -Cdebug-assertions -Ccodegen-units=1" "cargo" "build" "--manifest-path" "<REPO>/crates/contextra-ingest/fuzz/Cargo.toml" "--target" "x86_64-unknown-linux-gnu" "--release" "--config" "profile.release.debug=\"line-tables-only\"" "--bin" "fuzz_safe_xml"

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::exec_build
   2: <cargo_fuzz::project::FuzzProject>::exec_fuzz
   3: cargo_fuzz::main
   4: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   5: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   6: std::rt::lang_start_internal
   7: main
   8: <unknown>
   9: __libc_start_main
  10: _start
```

## `fuzz__mcp__fuzz_jsonrpc_parsing` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> <REPO>/crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> <REPO>/crates/contextra-store/src/budget.rs:164:21
    |
164 |     let _ = counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
    |                     ^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
164 -     let _ = counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
164 +     let _ = counter.try_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
    |

warning: use of deprecated method `std::sync::atomic::Atomic::<usize>::fetch_update`: renamed to `try_update` for consistency
   --> <REPO>/crates/contextra-store/src/memtable.rs:477:14
    |
477 |             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
477 -             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
477 +             .try_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |

warning: `contextra-store` (lib) generated 2 warnings (run `cargo fix --lib -p contextra-store` to apply 2 suggestions)
Error: failed to build fuzz script: ASAN_OPTIONS="detect_odr_violation=0" RUSTFLAGS=" -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares --cfg fuzzing -Cllvm-args=-simplifycfg-branch-fold-threshold=0 -Zsanitizer=address -Cllvm-args=-sanitizer-coverage-stack-depth -Cdebug-assertions -Ccodegen-units=1" "cargo" "build" "--manifest-path" "<REPO>/crates/contextra-mcp/fuzz/Cargo.toml" "--target" "x86_64-unknown-linux-gnu" "--release" "--config" "profile.release.debug=\"line-tables-only\"" "--bin" "fuzz_jsonrpc_parsing"

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::exec_build
   2: <cargo_fuzz::project::FuzzProject>::exec_fuzz
   3: cargo_fuzz::main
   4: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   5: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   6: std::rt::lang_start_internal
   7: main
   8: <unknown>
   9: __libc_start_main
  10: _start
```

## `fuzz__mcp__fuzz_prompt_injection_guard` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> <REPO>/crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
Error: failed to build fuzz script: ASAN_OPTIONS="detect_odr_violation=0" RUSTFLAGS=" -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares --cfg fuzzing -Cllvm-args=-simplifycfg-branch-fold-threshold=0 -Zsanitizer=address -Cllvm-args=-sanitizer-coverage-stack-depth -Cdebug-assertions -Ccodegen-units=1" "cargo" "build" "--manifest-path" "<REPO>/crates/contextra-mcp/fuzz/Cargo.toml" "--target" "x86_64-unknown-linux-gnu" "--release" "--config" "profile.release.debug=\"line-tables-only\"" "--bin" "fuzz_prompt_injection_guard"

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::exec_build
   2: <cargo_fuzz::project::FuzzProject>::exec_fuzz
   3: cargo_fuzz::main
   4: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   5: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   6: std::rt::lang_start_internal
   7: main
   8: <unknown>
   9: __libc_start_main
  10: _start
```

## `fuzz__vector__fuzz_hnsw_persistence` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> <REPO>/crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
Error: failed to build fuzz script: ASAN_OPTIONS="detect_odr_violation=0" RUSTFLAGS=" -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares --cfg fuzzing -Cllvm-args=-simplifycfg-branch-fold-threshold=0 -Zsanitizer=address -Cllvm-args=-sanitizer-coverage-stack-depth -Cdebug-assertions -Ccodegen-units=1" "cargo" "build" "--manifest-path" "<REPO>/crates/contextra-vector/fuzz/Cargo.toml" "--target" "x86_64-unknown-linux-gnu" "--release" "--config" "profile.release.debug=\"line-tables-only\"" "--bin" "fuzz_hnsw_persistence"

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::exec_build
   2: <cargo_fuzz::project::FuzzProject>::exec_fuzz
   3: cargo_fuzz::main
   4: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   5: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   6: std::rt::lang_start_internal
   7: main
   8: <unknown>
   9: __libc_start_main
  10: _start
```

## `fuzz__vector__hnsw_insert_search` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> <REPO>/crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:12:1
    |
 12 | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope
   --> <REPO>/crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant, associated function, or constant not found in `CorruptKind`
    |
   ::: <REPO>/crates/contextra-vector/src/error.rs:34:1
    |
 34 | pub enum CorruptKind {
    | -------------------- variant, associated function, or constant `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> <REPO>/crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
Error: failed to build fuzz script: ASAN_OPTIONS="detect_odr_violation=0" RUSTFLAGS=" -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares --cfg fuzzing -Cllvm-args=-simplifycfg-branch-fold-threshold=0 -Zsanitizer=address -Cllvm-args=-sanitizer-coverage-stack-depth -Cdebug-assertions -Ccodegen-units=1" "cargo" "build" "--manifest-path" "<REPO>/crates/contextra-vector/fuzz/Cargo.toml" "--target" "x86_64-unknown-linux-gnu" "--release" "--config" "profile.release.debug=\"line-tables-only\"" "--bin" "hnsw_insert_search"

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::exec_build
   2: <cargo_fuzz::project::FuzzProject>::exec_fuzz
   3: cargo_fuzz::main
   4: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   5: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   6: std::rt::lang_start_internal
   7: main
   8: <unknown>
   9: __libc_start_main
  10: _start
```

## `e2e_release_build` - FAIL

error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope | error[E0599]: no variant named `Corrupt` found for enum `FormatError`

```
   --> crates/contextra-vector/src/codec.rs:483:65
    |
483 |                     return Err(VectorError::Format(FormatError::Corrupt {
    |                                                                 ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:484:44
    |
484 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:489:54
    |
489 |                     VectorError::Format(FormatError::Corrupt {
    |                                                      ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:490:44
    |
490 |                         kind: CorruptKind::Other,
    |                                            ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:614:57
    |
614 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:615:36
    |
615 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:624:57
    |
624 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:625:36
    |
625 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:633:50
    |
633 |                 VectorError::Format(FormatError::Corrupt {
    |                                                  ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:634:40
    |
634 |                     kind: CorruptKind::Other,
    |                                        ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:639:46
    |
639 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:640:36
    |
640 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:739:57
    |
739 |             return Err(VectorError::Format(FormatError::Corrupt {
    |                                                         ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:740:36
    |
740 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0599]: no variant named `Corrupt` found for enum `FormatError`
   --> crates/contextra-vector/src/codec.rs:745:46
    |
745 |             VectorError::Format(FormatError::Corrupt {
    |                                              ^^^^^^^ variant not found in `FormatError`
    |
   ::: crates/contextra-vector/src/error.rs:12:1
    |
12  | pub enum FormatError {
    | -------------------- variant `Corrupt` not found here

error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope
   --> crates/contextra-vector/src/codec.rs:746:36
    |
746 |                 kind: CorruptKind::Other,
    |                                    ^^^^^ variant or associated item not found in `CorruptKind`
    |
   ::: crates/contextra-vector/src/error.rs:34:1
    |
34  | pub enum CorruptKind {
    | -------------------- variant or associated item `Other` not found for this enum

error[E0004]: non-exhaustive patterns: `_` not covered
  --> crates/contextra-vector/src/codec.rs:58:11
   |
58 |     match metric {
   |           ^^^^^^ pattern `_` not covered
   |
note: `DistanceMetric` defined here
  --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
   |
20 | pub enum DistanceMetric {
   | ^^^^^^^^^^^^^^^^^^^^^^^
   = note: the matched value is of type `DistanceMetric`
   = note: `DistanceMetric` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
61 ~         DistanceMetric::DotProduct => 2,
62 ~         _ => todo!(),
   |

   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
Some errors have detailed explanations: E0004, E0277, E0599.
For more information about an error, try `rustc --explain E0004`.
warning: `contextra-vector` (lib) generated 1 warning
error: could not compile `contextra-vector` (lib) due to 56 previous errors; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
```

## `miri__store__sb` - PARTIAL

Zeitlimit 20 min, 107 Tests ok, 0 ausgelassen (Iterationen per cfg!(miri) kuerzen)

```
test erasure::pending::tests::pending_decode_defekt_ist_strukturiert ... ok
test erasure::pending::tests::pending_paths_must_be_safe_and_store_relative ... ok
test erasure::pending::tests::retry_until_drained_wartet_backoff_ab_und_stoppt_am_limit ... ok
test erasure::pending::tests::test_pending_delete_roundtrip_and_not_found ... ignored, requires OS fsync
test erasure::purge_lsm::ka01_tests::blind_store_scanner_never_mints_witness ... ignored, requires OS fsync
test erasure::purge_lsm::ka01_tests::erase_replacement_name_bleibt_beschraenkt ... ok
test erasure::purge_segments::tests::next_rewritten_name_never_collides_with_existing_suffix ... ok
test erasure::purge_segments::tests::rewritten_name_replaces_previous_suffix ... ok
test erasure::quarantine_restart_tests::discard_quarantine_sync_dir_fehler_ist_fail_closed ... ok
test erasure::quarantine_restart_tests::neustart_setzt_quarantaene_frist_neu ... ignored, requires OS fsync
test erasure::quarantine_restart_tests::scan_and_prune_quarantine_sync_dir_fehler_ist_fail_closed ... ok
test file_lease::tests::lease_blocks_erase_as_pending ... ok
test io_budget::tests::test_io_budget_interactive_never_throttled ... ok
test io_budget::tests::test_io_budget_unlimited_when_zero ... ok
test io_seam::append_file::tests::b514_append_durable_write_zero_err_poisons_immediately ... ok
test io_seam::append_file::tests::b514_truncate_durable_rejects_poisoned_and_poisons_on_set_len_error ... ok
test io_seam::append_file::tests::eio_vergiftet_handle_ohne_rollback_sync ... ok
test io_seam::append_file::tests::enospc_rollt_zurueck_ohne_handle_zu_vergiften ... ok
test io_seam::real_fs::tests::real_fs_sync_dir_delegates_and_keeps_notfound ... ignored, requires OS fsync (D-09)
test limits::tests::encoded_len_matches_mfw5_encoder ... ok
test lsm::actor::tests::actor_pipeline_assigns_seq_and_slots_and_fcw_and_catalog ... ignored, requires OS fsync
test lsm::actor::tests::b548_bg_prezero_calls_advise_dontneed ... ok
test lsm::actor::tests::b548_write_buf_shrinks_after_large_commit ... ok
test lsm::actor::tests::manifest_slots_match_receipt ... ignored, requires OS fsync
test lsm::actor::tests::retire_with_stale_generation_is_rejected ... ignored, requires OS fsync
test lsm::actor::tests::s05_adaptive_batch_policy_zero_for_p0_and_single_writer ... ok
test lsm::actor::tests::s05_bg_prezero_and_wa_stats_steady_state ... ignored, requires OS fsync
test lsm::actor::tests::sb32_submit_waits_for_budget_until_write_deadline ... ignored, requires OS fsync
test lsm::actor::tests::shutdown_queued_during_failing_sync_waits_for_applier ... ignored, requires OS fsync
test lsm::actor::tests::t_out_2_and_3_poison_and_budget_rejection_boundaries ... ignored, requires OS fsync
test lsm::catalog_state::tests::active_source_cannot_be_marked_purged ... ok
test lsm::catalog_state::tests::corrupt_versioned_manifest_rejected ... ok
test lsm::catalog_state::tests::delete_keeps_source_slots_as_retired ... ok
test lsm::catalog_state::tests::failed_batch_rolls_back_everything ... ok
test lsm::catalog_state::tests::slot_ops_of_other_generation_rejected ... ok
test lsm::catalog_state::tests::slots_accumulate_across_versions_until_purged ... ok
test lsm::catalog_state::tests::snapshot_roundtrip ... ok
test lsm::catalog_state::tests::source_snapshot_roundtrip_keeps_slots_and_state ... ok
test lsm::lock_order::operation_tests::joined_operations_are_checked_separately ... ok
test lsm::lock_order::operation_tests::nested_operation_inherits_the_outer_locks - should panic ... ok
test lsm::lock_order::tests::ascending_acquisition_and_reacquisition_are_accepted ... ok
test lsm::lock_order::tests::descending_acquisition_is_rejected - should panic ... ok
test lsm::lock_order::tests::ranks_are_strictly_ascending ... ok
test lsm::lock_order::tests::s07_lock_inventory_covers_all_ranks_and_forbids_sync_await ... ok
test lsm::pins::tests::every_truncation_and_bit_flip_is_rejected ... ok
test lsm::pins::tests::golden_pins_v1_decodes_and_reencodes ... ok
test lsm::recovery::tests::reserve_fallback_folgt_dem_profil ... ok
test lsm::tests::commit_tests::test_clock_port_integration_with_manual_clock ... ignored, requires OS fsync
test lsm::tests::commit_tests::test_delete ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_delete_memory_capacity_exceeded ... ignored, requires OS fsync
test lsm::tests::commit_tests::test_delete_prefix_removes_all_matching_keys ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_input_boundary_guards ... ignored, requires OS fsync
test lsm::tests::commit_tests::test_lsm_commit_append_failure_poisons_store ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_lsm_storage_delete_many_uses_single_batch ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_memory_only_commit_succeeds ... ignored, requires OS fsync
test lsm::tests::commit_tests::test_overwrite ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_put_get_roundtrip ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_rollback ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_sequence_numbers_strictly_monotonic_across_concurrent_commits ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_system_pressure_monitor_integration ... ignored, requires OS fsync
test lsm::tests::flush_tests::test_close_durability ... ignored, requires OS fsync
test lsm::tests::flush_tests::test_compaction_roundtrip ... ignored, requires OS fsync
test lsm::tests::flush_tests::test_flush_creates_sstable ... ignored, requires OS fsync
test lsm::tests::flush_tests::test_flush_phase3_failure_retains_immutable_memtable_and_data ... ignored, requires OS fsync (D-09)
test lsm::tests::flush_tests::test_pin_unpin_checkpoint_prevents_gc ... ignored, requires OS fsync
test lsm::tests::flush_tests::test_sstable_ordering_after_consecutive_flushes ... ignored, requires OS fsync (D-09)
test lsm::tests::merge_restart_tests::b40_reopen_after_close_during_merge_keeps_referenced_files ... ignored, requires OS fsync (D-09)
test lsm::tests::merge_restart_tests::b40_reopen_after_close_during_merge_keeps_referenced_files_20_seeds ... ignored, Laufzeit rund 5 Minuten; B-40, Befehl im Crate-Backlog
test lsm::tests::mvcc_tests::test_commit_mutex_released_before_flusher_await ... ignored, requires OS fsync
test lsm::tests::mvcc_tests::test_concurrent_flush_and_get_at_seq_isolation ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_concurrent_get_and_flush_latency ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_delete_prefix_batch_single_tx_buffer_lock ... ignored, requires OS fsync
test lsm::tests::mvcc_tests::test_flush_during_active_snapshot_isolation_stress ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_flush_during_read_transaction_snapshot_isolation ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_lsm_put_if_absent_parallel_two_tasks ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_lsm_put_if_absent_stress_200_tasks ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_parallel_flush_counter_no_race ... ignored, requires OS fsync
test lsm::tests::mvcc_tests::test_put_if_absent_no_commit_mutex_hold ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_put_if_absent_sees_uncommitted_concurrent_stage ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_put_if_absent_succeeds_alongside_flush ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_snapshot_single_load_invariant ... ignored, requires OS fsync
test lsm::tests::mvcc_tests::test_two_instances_independent_flush_counters ... ignored, requires OS fsync
test lsm::tests::recovery_tests::block_cache_respects_budget ... ignored, requires OS fsync
test lsm::tests::recovery_tests::recovery_policy_fails_or_quarantines_unmanifested_sstables ... ignored, requires OS fsync
test lsm::tests::recovery_tests::test_recovery_scan_ignores_and_removes_tmp_files ... ignored, requires OS fsync
test lsm::tests::recovery_tests::test_rollback_to_tx_rejects_past_commit_seq_on_append_only_mfw5 ... ignored, requires OS fsync (D-09)
test lsm::tests::recovery_tests::test_startup_flush_before_wal_cleanup ... ignored, requires OS fsync
test lsm::tests::recovery_tests::test_wal_survives_process_restart ... ignored, requires OS fsync
test lsm::tests::recovery_tests::test_wal_uuid_sidecar_cleaned_up_on_startup ... ignored, requires OS fsync
test lsm::tests::scan_tests::test_bounded_scan_and_prefix_bounded_limits_candidate_evaluation ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_get_at_seq_mvcc_sequence_correctness ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_get_nonexistent ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_get_records_read_op ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_mvcc_snapshot_isolation ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_prop_lsm_scan_prefix_at_consistency ... ignored, requires OS fsync
test lsm::tests::scan_tests::test_scan_bounded_pagination_matches_full_scan ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_bounded_rejects_oversized_internal_merge ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_bounded_respects_accumulator_ceiling_with_wide_range ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_bounded_respects_limit_and_cursor ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_prefix_at_mvcc_sequence_filtering ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_prefix_at_snapshot_isolation ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_prefix_at_tombstone_isolation ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_prefix_at_uncommitted_isolation ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_prefix_bounded_pagination ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_prefix_memtable_shadows_sstable ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_range ... ignored, requires OS fsync (D-09)
test lsm::tests::segment_merge_tests::b511_boot_drain_keeps_manifest_referenced_segment ... ignored, requires OS fsync (D-09)
test lsm::tests::segment_merge_tests::b511_boot_drain_keeps_manifest_referenced_sstable ... ignored, requires OS fsync (D-09)
test lsm::tests::segment_merge_tests::b511_boot_drain_removes_unreferenced_entry ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::b511_commit_window_preserves_segment_on_manifest_poison ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::b511_commit_window_reads_pending_names_under_flush_mutex ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::p1_flush_sweep_must_not_delete_in_progress_merge_output ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::p1_publication_crash_windows_leave_manifest_consistent_on_reopen ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::p1_stage2_drain_pending_skips_manifest_referenced_file ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::p2_restart_segment_counter_must_not_collide_with_merge_input ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::s01_b511_stress_repro_forced_merges_and_reopens ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::s01_fail_soft_missing_vis_segment_opens_and_flags_rebuild ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::s01_file_ledger_positive_control_catches_unlink_of_live_manifest_file ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::s01_orphan_inventory_quarantines_then_deletes_after_two_clean_opens ... ignored, requires OS fsync
test lsm::tests::sim_tests::s07_deterministic_sim_10k_seeds_nightly ... ignored, requires tokio current_thread sim
test lsm::tests::sim_tests::s07_deterministic_sim_50_seeds_crash_reopen_invariants ... ignored, requires tokio current_thread sim
test lsm::tests::sim_tests::s07_deterministic_sim_positive_control_catches_injected_bug ... ignored, requires tokio current_thread sim
test manifest::rollover::cancel_tests::cancelled_rollover_never_loses_acknowledged_appends ... ignored, requires OS fsync
test manifest::rollover::cancel_tests::rollover_keeps_segment_state_behind_applied_seq ... ignored, requires OS fsync
test manifest::state::rollover_tests::rollover_keeps_artifacts_seq_behind_applied_seq ... ok
test manifest::state::rollover_tests::rollover_keeps_restorable_state ... ok
test manifest::tests::manifest_append_batch_is_one_frame_and_validation_is_atomic ... ignored, requires OS fsync
test manifest::tests::manifest_append_enospc_midframe ... ok
test manifest::tests::manifest_load_propagates_vfs_read_errors ... ok
test manifest::tests::manifest_open_truncates_torn_tail_before_next_append ... ignored, requires OS fsync
test manifest::tests::manifest_rejects_complete_malformed_final_frame ... ignored, requires OS fsync
test manifest::tests::manifest_rollover_crash_vfs_preserves_previously_committed_state ... ok
test manifest::tests::manifest_rollover_keeps_wal_hwm_and_dead_sstables ... ignored, requires OS fsync
test manifest::tests::manifest_rollover_post_rename_fault_poisons_handle ... ok
test manifest::tests::manifest_rollover_racing_append_keeps_both_catalog_entries ... ignored, requires OS fsync
test manifest::tests::manifest_v1_is_migrated_with_backup_to_v2_snapshot ... ignored, requires OS fsync
test manifest::tests::manifest_v2_batch_and_snapshot_frames_roundtrip ... ok
test manifest::tests::test_manifest_crc_corruption_detection ... ignored, requires OS fsync
test manifest::tests::test_manifest_entry_roundtrip ... ok
test manifest::tests::test_manifest_explicit_rollover ... ignored, requires OS fsync
test manifest::tests::test_manifest_poisoning_on_fsync_failure ... ignored, requires OS fsync
test manifest::tests::test_manifest_replace_tail_truncation_discards_incomplete_replace ... ignored, requires OS fsync
test manifest::tests::test_manifest_rollover_crash_injection_preserves_old_manifest ... ignored, requires OS fsync
test manifest::tests::test_manifest_rollover_reduces_size_and_preserves_live_sstables ... ignored, requires OS fsync
test manifest::tests::test_manifest_rollover_restart_recovery ... ignored, requires OS fsync
test manifest::tests::test_manifest_truncated_tail_recovery ... ignored, requires OS fsync
test manifest::tests::test_reconstruct_valid_sstables ... ok
test manifest::tests::v2_tail_kandidat_fuer_jede_schnittlaenge_und_eintragsart ... ok
test memtable::miri_memtable::miri_memtable_put_get_scan_rollback ... ok
test memtable::tests::test_concurrent_put_no_data_loss ... ok
test memtable::tests::test_concurrent_writer_and_range_scanner ... ok
test memtable::tests::test_empty_memtable_edge_cases ... ok
test memtable::tests::test_iter_all_versions ... ok
test memtable::tests::test_iter_latest ... ok
test memtable::tests::test_iter_ordering_across_shards ... ok
test memtable::tests::test_mvcc_get_at_seq ... ok
test memtable::tests::test_mvcc_tombstone_binary_search ... ok
test memtable::tests::test_out_of_order_seq_put ... ok
test memtable::tests::test_put_get ... ok
test memtable::tests::test_saturating_sub_size_underflow_saturates_to_zero ... ok
test memtable::tests::test_scan_prefix_into_and_scan_range_into ... ok
test memtable::tests::test_scan_prefix_into_bit_identity_with_iter ... ok
test memtable::tests::test_size_estimation_accuracy ... ok
test memtable::tests::test_transaction_rollback ... ok
test record::tests::chunk_record_canonical_roundtrip_and_reuse_predicates ... ok
test record::tests::document_manifest_roundtrip_and_acl_upsert_classification ... ok
test record::tests::physical_keys_encode_decode_roundtrip_and_big_endian_order ... ok
test record::tests::prop_chunk_record_reuse_only_on_byte_equality ... ok
test sealed_blob::tests::rejects_plaintext_wrong_class_and_bitflip ... ok
test sealed_blob::tests::roundtrip_and_no_plaintext ... ok
test sealed_blob::tests::without_key_is_identity ... ok
test segments::reserve_tests::reserve_je_profil_entspricht_inv_enospc_1 ... ok
test segments::reserve_tests::standard_reserve_deckt_zwei_neuschreib_dateien ... ok
test sstable::block_cache::tests::s3_fifo_ghost_promotes_to_main ... ok
test sstable::block_cache::tests::s3_fifo_resists_sequential_scan ... ok
test sstable::block_cache::tests::s3_fifo_respects_capacity_and_evict_file ... ok
test sstable::bloom::miri_bloom::miri_bloom_rejects_truncated_input ... ok
test sstable::bloom::miri_bloom::miri_bloom_roundtrip_and_membership ... ok
test sstable::reader::b546_tests::b546_direct_read_handles_eintr_and_partial_aligned_reads ... ok
test sstable::tests::b501_default_sstable_uses_pread_not_mmap ... ignored, requires OS fsync (D-09)
test sstable::tests::test_binary_search_vs_linear_search_equivalence ... ok
test sstable::tests::test_block_binary_search_duplicate_keys_returns_first_index ... ok
test sstable::tests::test_block_bloom_filter_v4 ... ok
test sstable::tests::test_block_builder_min_max_clamping ... ok
test sstable::tests::test_block_builder_min_size ... ok
test sstable::tests::test_block_cache_32_concurrent_readers_hotset_latency ... ok
test sstable::tests::test_block_cache_byte_capacity_eviction_threshold ... ok
test sstable::tests::test_block_cache_eviction_under_load ... ok
test sstable::tests::test_block_cache_extreme_values ... ok
test sstable::tests::test_block_cache_sequential_scan_sharding_distribution ... ok
test sstable::tests::test_block_cache_shards_config_validation ... ignored, requires OS fsync (D-09)
test sstable::tests::test_bloom_filter_boundary_clamping ... ok
test sstable::tests::test_bloom_filter_fpr_within_bounds ... ok
test sstable::tests::test_bloom_filter_integration ... ignored, requires OS fsync (D-09)
test sstable::tests::test_bloom_filter_no_probe_repetition ... ok
test sstable::tests::test_bloom_filter_roundtrip_and_too_short_bytes ... ok
test sstable::tests::test_mfsx_bloom_filter_crc_recovery_no_false_rejections ... ignored, requires OS fsync (D-09)
test sstable::tests::test_mmap_concurrent_readers ... ignored, requires OS fsync (D-09)
test sstable::tests::test_mmap_read_correct_values ... ignored, requires OS fsync (D-09)
test sstable::tests::test_sharded_block_cache_concurrency_stress ... 
```

## `miri__store__tb` - PARTIAL

Zeitlimit 20 min, 107 Tests ok, 0 ausgelassen (Iterationen per cfg!(miri) kuerzen)

```
test erasure::pending::tests::pending_decode_defekt_ist_strukturiert ... ok
test erasure::pending::tests::pending_paths_must_be_safe_and_store_relative ... ok
test erasure::pending::tests::retry_until_drained_wartet_backoff_ab_und_stoppt_am_limit ... ok
test erasure::pending::tests::test_pending_delete_roundtrip_and_not_found ... ignored, requires OS fsync
test erasure::purge_lsm::ka01_tests::blind_store_scanner_never_mints_witness ... ignored, requires OS fsync
test erasure::purge_lsm::ka01_tests::erase_replacement_name_bleibt_beschraenkt ... ok
test erasure::purge_segments::tests::next_rewritten_name_never_collides_with_existing_suffix ... ok
test erasure::purge_segments::tests::rewritten_name_replaces_previous_suffix ... ok
test erasure::quarantine_restart_tests::discard_quarantine_sync_dir_fehler_ist_fail_closed ... ok
test erasure::quarantine_restart_tests::neustart_setzt_quarantaene_frist_neu ... ignored, requires OS fsync
test erasure::quarantine_restart_tests::scan_and_prune_quarantine_sync_dir_fehler_ist_fail_closed ... ok
test file_lease::tests::lease_blocks_erase_as_pending ... ok
test io_budget::tests::test_io_budget_interactive_never_throttled ... ok
test io_budget::tests::test_io_budget_unlimited_when_zero ... ok
test io_seam::append_file::tests::b514_append_durable_write_zero_err_poisons_immediately ... ok
test io_seam::append_file::tests::b514_truncate_durable_rejects_poisoned_and_poisons_on_set_len_error ... ok
test io_seam::append_file::tests::eio_vergiftet_handle_ohne_rollback_sync ... ok
test io_seam::append_file::tests::enospc_rollt_zurueck_ohne_handle_zu_vergiften ... ok
test io_seam::real_fs::tests::real_fs_sync_dir_delegates_and_keeps_notfound ... ignored, requires OS fsync (D-09)
test limits::tests::encoded_len_matches_mfw5_encoder ... ok
test lsm::actor::tests::actor_pipeline_assigns_seq_and_slots_and_fcw_and_catalog ... ignored, requires OS fsync
test lsm::actor::tests::b548_bg_prezero_calls_advise_dontneed ... ok
test lsm::actor::tests::b548_write_buf_shrinks_after_large_commit ... ok
test lsm::actor::tests::manifest_slots_match_receipt ... ignored, requires OS fsync
test lsm::actor::tests::retire_with_stale_generation_is_rejected ... ignored, requires OS fsync
test lsm::actor::tests::s05_adaptive_batch_policy_zero_for_p0_and_single_writer ... ok
test lsm::actor::tests::s05_bg_prezero_and_wa_stats_steady_state ... ignored, requires OS fsync
test lsm::actor::tests::sb32_submit_waits_for_budget_until_write_deadline ... ignored, requires OS fsync
test lsm::actor::tests::shutdown_queued_during_failing_sync_waits_for_applier ... ignored, requires OS fsync
test lsm::actor::tests::t_out_2_and_3_poison_and_budget_rejection_boundaries ... ignored, requires OS fsync
test lsm::catalog_state::tests::active_source_cannot_be_marked_purged ... ok
test lsm::catalog_state::tests::corrupt_versioned_manifest_rejected ... ok
test lsm::catalog_state::tests::delete_keeps_source_slots_as_retired ... ok
test lsm::catalog_state::tests::failed_batch_rolls_back_everything ... ok
test lsm::catalog_state::tests::slot_ops_of_other_generation_rejected ... ok
test lsm::catalog_state::tests::slots_accumulate_across_versions_until_purged ... ok
test lsm::catalog_state::tests::snapshot_roundtrip ... ok
test lsm::catalog_state::tests::source_snapshot_roundtrip_keeps_slots_and_state ... ok
test lsm::lock_order::operation_tests::joined_operations_are_checked_separately ... ok
test lsm::lock_order::operation_tests::nested_operation_inherits_the_outer_locks - should panic ... ok
test lsm::lock_order::tests::ascending_acquisition_and_reacquisition_are_accepted ... ok
test lsm::lock_order::tests::descending_acquisition_is_rejected - should panic ... ok
test lsm::lock_order::tests::ranks_are_strictly_ascending ... ok
test lsm::lock_order::tests::s07_lock_inventory_covers_all_ranks_and_forbids_sync_await ... ok
test lsm::pins::tests::every_truncation_and_bit_flip_is_rejected ... ok
test lsm::pins::tests::golden_pins_v1_decodes_and_reencodes ... ok
test lsm::recovery::tests::reserve_fallback_folgt_dem_profil ... ok
test lsm::tests::commit_tests::test_clock_port_integration_with_manual_clock ... ignored, requires OS fsync
test lsm::tests::commit_tests::test_delete ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_delete_memory_capacity_exceeded ... ignored, requires OS fsync
test lsm::tests::commit_tests::test_delete_prefix_removes_all_matching_keys ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_input_boundary_guards ... ignored, requires OS fsync
test lsm::tests::commit_tests::test_lsm_commit_append_failure_poisons_store ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_lsm_storage_delete_many_uses_single_batch ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_memory_only_commit_succeeds ... ignored, requires OS fsync
test lsm::tests::commit_tests::test_overwrite ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_put_get_roundtrip ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_rollback ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_sequence_numbers_strictly_monotonic_across_concurrent_commits ... ignored, requires OS fsync (D-09)
test lsm::tests::commit_tests::test_system_pressure_monitor_integration ... ignored, requires OS fsync
test lsm::tests::flush_tests::test_close_durability ... ignored, requires OS fsync
test lsm::tests::flush_tests::test_compaction_roundtrip ... ignored, requires OS fsync
test lsm::tests::flush_tests::test_flush_creates_sstable ... ignored, requires OS fsync
test lsm::tests::flush_tests::test_flush_phase3_failure_retains_immutable_memtable_and_data ... ignored, requires OS fsync (D-09)
test lsm::tests::flush_tests::test_pin_unpin_checkpoint_prevents_gc ... ignored, requires OS fsync
test lsm::tests::flush_tests::test_sstable_ordering_after_consecutive_flushes ... ignored, requires OS fsync (D-09)
test lsm::tests::merge_restart_tests::b40_reopen_after_close_during_merge_keeps_referenced_files ... ignored, requires OS fsync (D-09)
test lsm::tests::merge_restart_tests::b40_reopen_after_close_during_merge_keeps_referenced_files_20_seeds ... ignored, Laufzeit rund 5 Minuten; B-40, Befehl im Crate-Backlog
test lsm::tests::mvcc_tests::test_commit_mutex_released_before_flusher_await ... ignored, requires OS fsync
test lsm::tests::mvcc_tests::test_concurrent_flush_and_get_at_seq_isolation ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_concurrent_get_and_flush_latency ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_delete_prefix_batch_single_tx_buffer_lock ... ignored, requires OS fsync
test lsm::tests::mvcc_tests::test_flush_during_active_snapshot_isolation_stress ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_flush_during_read_transaction_snapshot_isolation ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_lsm_put_if_absent_parallel_two_tasks ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_lsm_put_if_absent_stress_200_tasks ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_parallel_flush_counter_no_race ... ignored, requires OS fsync
test lsm::tests::mvcc_tests::test_put_if_absent_no_commit_mutex_hold ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_put_if_absent_sees_uncommitted_concurrent_stage ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_put_if_absent_succeeds_alongside_flush ... ignored, requires OS fsync (D-09)
test lsm::tests::mvcc_tests::test_snapshot_single_load_invariant ... ignored, requires OS fsync
test lsm::tests::mvcc_tests::test_two_instances_independent_flush_counters ... ignored, requires OS fsync
test lsm::tests::recovery_tests::block_cache_respects_budget ... ignored, requires OS fsync
test lsm::tests::recovery_tests::recovery_policy_fails_or_quarantines_unmanifested_sstables ... ignored, requires OS fsync
test lsm::tests::recovery_tests::test_recovery_scan_ignores_and_removes_tmp_files ... ignored, requires OS fsync
test lsm::tests::recovery_tests::test_rollback_to_tx_rejects_past_commit_seq_on_append_only_mfw5 ... ignored, requires OS fsync (D-09)
test lsm::tests::recovery_tests::test_startup_flush_before_wal_cleanup ... ignored, requires OS fsync
test lsm::tests::recovery_tests::test_wal_survives_process_restart ... ignored, requires OS fsync
test lsm::tests::recovery_tests::test_wal_uuid_sidecar_cleaned_up_on_startup ... ignored, requires OS fsync
test lsm::tests::scan_tests::test_bounded_scan_and_prefix_bounded_limits_candidate_evaluation ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_get_at_seq_mvcc_sequence_correctness ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_get_nonexistent ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_get_records_read_op ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_mvcc_snapshot_isolation ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_prop_lsm_scan_prefix_at_consistency ... ignored, requires OS fsync
test lsm::tests::scan_tests::test_scan_bounded_pagination_matches_full_scan ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_bounded_rejects_oversized_internal_merge ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_bounded_respects_accumulator_ceiling_with_wide_range ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_bounded_respects_limit_and_cursor ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_prefix_at_mvcc_sequence_filtering ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_prefix_at_snapshot_isolation ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_prefix_at_tombstone_isolation ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_prefix_at_uncommitted_isolation ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_prefix_bounded_pagination ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_prefix_memtable_shadows_sstable ... ignored, requires OS fsync (D-09)
test lsm::tests::scan_tests::test_scan_range ... ignored, requires OS fsync (D-09)
test lsm::tests::segment_merge_tests::b511_boot_drain_keeps_manifest_referenced_segment ... ignored, requires OS fsync (D-09)
test lsm::tests::segment_merge_tests::b511_boot_drain_keeps_manifest_referenced_sstable ... ignored, requires OS fsync (D-09)
test lsm::tests::segment_merge_tests::b511_boot_drain_removes_unreferenced_entry ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::b511_commit_window_preserves_segment_on_manifest_poison ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::b511_commit_window_reads_pending_names_under_flush_mutex ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::p1_flush_sweep_must_not_delete_in_progress_merge_output ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::p1_publication_crash_windows_leave_manifest_consistent_on_reopen ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::p1_stage2_drain_pending_skips_manifest_referenced_file ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::p2_restart_segment_counter_must_not_collide_with_merge_input ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::s01_b511_stress_repro_forced_merges_and_reopens ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::s01_fail_soft_missing_vis_segment_opens_and_flags_rebuild ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::s01_file_ledger_positive_control_catches_unlink_of_live_manifest_file ... ignored, requires OS fsync
test lsm::tests::segment_merge_tests::s01_orphan_inventory_quarantines_then_deletes_after_two_clean_opens ... ignored, requires OS fsync
test lsm::tests::sim_tests::s07_deterministic_sim_10k_seeds_nightly ... ignored, requires tokio current_thread sim
test lsm::tests::sim_tests::s07_deterministic_sim_50_seeds_crash_reopen_invariants ... ignored, requires tokio current_thread sim
test lsm::tests::sim_tests::s07_deterministic_sim_positive_control_catches_injected_bug ... ignored, requires tokio current_thread sim
test manifest::rollover::cancel_tests::cancelled_rollover_never_loses_acknowledged_appends ... ignored, requires OS fsync
test manifest::rollover::cancel_tests::rollover_keeps_segment_state_behind_applied_seq ... ignored, requires OS fsync
test manifest::state::rollover_tests::rollover_keeps_artifacts_seq_behind_applied_seq ... ok
test manifest::state::rollover_tests::rollover_keeps_restorable_state ... ok
test manifest::tests::manifest_append_batch_is_one_frame_and_validation_is_atomic ... ignored, requires OS fsync
test manifest::tests::manifest_append_enospc_midframe ... ok
test manifest::tests::manifest_load_propagates_vfs_read_errors ... ok
test manifest::tests::manifest_open_truncates_torn_tail_before_next_append ... ignored, requires OS fsync
test manifest::tests::manifest_rejects_complete_malformed_final_frame ... ignored, requires OS fsync
test manifest::tests::manifest_rollover_crash_vfs_preserves_previously_committed_state ... ok
test manifest::tests::manifest_rollover_keeps_wal_hwm_and_dead_sstables ... ignored, requires OS fsync
test manifest::tests::manifest_rollover_post_rename_fault_poisons_handle ... ok
test manifest::tests::manifest_rollover_racing_append_keeps_both_catalog_entries ... ignored, requires OS fsync
test manifest::tests::manifest_v1_is_migrated_with_backup_to_v2_snapshot ... ignored, requires OS fsync
test manifest::tests::manifest_v2_batch_and_snapshot_frames_roundtrip ... ok
test manifest::tests::test_manifest_crc_corruption_detection ... ignored, requires OS fsync
test manifest::tests::test_manifest_entry_roundtrip ... ok
test manifest::tests::test_manifest_explicit_rollover ... ignored, requires OS fsync
test manifest::tests::test_manifest_poisoning_on_fsync_failure ... ignored, requires OS fsync
test manifest::tests::test_manifest_replace_tail_truncation_discards_incomplete_replace ... ignored, requires OS fsync
test manifest::tests::test_manifest_rollover_crash_injection_preserves_old_manifest ... ignored, requires OS fsync
test manifest::tests::test_manifest_rollover_reduces_size_and_preserves_live_sstables ... ignored, requires OS fsync
test manifest::tests::test_manifest_rollover_restart_recovery ... ignored, requires OS fsync
test manifest::tests::test_manifest_truncated_tail_recovery ... ignored, requires OS fsync
test manifest::tests::test_reconstruct_valid_sstables ... ok
test manifest::tests::v2_tail_kandidat_fuer_jede_schnittlaenge_und_eintragsart ... ok
test memtable::miri_memtable::miri_memtable_put_get_scan_rollback ... ok
test memtable::tests::test_concurrent_put_no_data_loss ... ok
test memtable::tests::test_concurrent_writer_and_range_scanner ... ok
test memtable::tests::test_empty_memtable_edge_cases ... ok
test memtable::tests::test_iter_all_versions ... ok
test memtable::tests::test_iter_latest ... ok
test memtable::tests::test_iter_ordering_across_shards ... ok
test memtable::tests::test_mvcc_get_at_seq ... ok
test memtable::tests::test_mvcc_tombstone_binary_search ... ok
test memtable::tests::test_out_of_order_seq_put ... ok
test memtable::tests::test_put_get ... ok
test memtable::tests::test_saturating_sub_size_underflow_saturates_to_zero ... ok
test memtable::tests::test_scan_prefix_into_and_scan_range_into ... ok
test memtable::tests::test_scan_prefix_into_bit_identity_with_iter ... ok
test memtable::tests::test_size_estimation_accuracy ... ok
test memtable::tests::test_transaction_rollback ... ok
test record::tests::chunk_record_canonical_roundtrip_and_reuse_predicates ... ok
test record::tests::document_manifest_roundtrip_and_acl_upsert_classification ... ok
test record::tests::physical_keys_encode_decode_roundtrip_and_big_endian_order ... ok
test record::tests::prop_chunk_record_reuse_only_on_byte_equality ... ok
test sealed_blob::tests::rejects_plaintext_wrong_class_and_bitflip ... ok
test sealed_blob::tests::roundtrip_and_no_plaintext ... ok
test sealed_blob::tests::without_key_is_identity ... ok
test segments::reserve_tests::reserve_je_profil_entspricht_inv_enospc_1 ... ok
test segments::reserve_tests::standard_reserve_deckt_zwei_neuschreib_dateien ... ok
test sstable::block_cache::tests::s3_fifo_ghost_promotes_to_main ... ok
test sstable::block_cache::tests::s3_fifo_resists_sequential_scan ... ok
test sstable::block_cache::tests::s3_fifo_respects_capacity_and_evict_file ... ok
test sstable::bloom::miri_bloom::miri_bloom_rejects_truncated_input ... ok
test sstable::bloom::miri_bloom::miri_bloom_roundtrip_and_membership ... ok
test sstable::reader::b546_tests::b546_direct_read_handles_eintr_and_partial_aligned_reads ... ok
test sstable::tests::b501_default_sstable_uses_pread_not_mmap ... ignored, requires OS fsync (D-09)
test sstable::tests::test_binary_search_vs_linear_search_equivalence ... ok
test sstable::tests::test_block_binary_search_duplicate_keys_returns_first_index ... ok
test sstable::tests::test_block_bloom_filter_v4 ... ok
test sstable::tests::test_block_builder_min_max_clamping ... ok
test sstable::tests::test_block_builder_min_size ... ok
test sstable::tests::test_block_cache_32_concurrent_readers_hotset_latency ... ok
test sstable::tests::test_block_cache_byte_capacity_eviction_threshold ... ok
test sstable::tests::test_block_cache_eviction_under_load ... ok
test sstable::tests::test_block_cache_extreme_values ... ok
test sstable::tests::test_block_cache_sequential_scan_sharding_distribution ... ok
test sstable::tests::test_block_cache_shards_config_validation ... ignored, requires OS fsync (D-09)
test sstable::tests::test_bloom_filter_boundary_clamping ... ok
test sstable::tests::test_bloom_filter_fpr_within_bounds ... ok
test sstable::tests::test_bloom_filter_integration ... ignored, requires OS fsync (D-09)
test sstable::tests::test_bloom_filter_no_probe_repetition ... ok
test sstable::tests::test_bloom_filter_roundtrip_and_too_short_bytes ... ok
test sstable::tests::test_mfsx_bloom_filter_crc_recovery_no_false_rejections ... ignored, requires OS fsync (D-09)
test sstable::tests::test_mmap_concurrent_readers ... ignored, requires OS fsync (D-09)
test sstable::tests::test_mmap_read_correct_values ... ignored, requires OS fsync (D-09)
test sstable::tests::test_sharded_block_cache_concurrency_stress ... 
```

## `san__tsan__store` - PARTIAL

test:core: Zeitlimit 20 min

```
test recovery_salt_dirlock::test_dirlock_same_process_conflict ... ok

running 1 test
test recovery_salt_dirlock::test_dirlock_subprocess_conflict ... ok
test rollback_fail_closed::acknowledged_commits_survive_a_cancelled_rollback ... ok
test scan_limits_and_ranges::test_memtable_scan_range_equal_excluded_bounds_does_not_panic ... ok
test scan_limits_and_ranges::test_memtable_scan_range_inverted_bounds_does_not_panic ... ok
test scan_limits_and_ranges::test_range_bounds_validation_helper ... ok
test scan_prefix_blocks::scan_prefix_blocks_bricht_bei_callback_fehler_ab ... ok
test scan_prefix_blocks::scan_prefix_blocks_leeres_praefix_ruft_callback_nicht_auf ... ok
test scan_prefix_blocks::scan_prefix_blocks_liefert_gleiches_ergebnis_in_2048er_bloecken ... ok
test scan_seek_and_lock_release::test_scan_bytes_and_block_index_seek_correctness ... ok
test sealed_read_path::dropping_the_last_reader_releases_the_mapping ... ok
test sealed_read_path::multi_get_at_matches_individual_reads ... ok
test sealed_read_path::read_path_sources_never_use_the_blocking_pool ... ok
test sealed_read_path::reads_complete_while_the_blocking_pool_is_saturated ... ok
test sealed_read_path::sstable_direct_io_hat_keinen_page_cache_zuwachs ... ok
test sealed_read_path::sstable_direct_io_tmpfs_fallback ... ok
test sealed_read_path::sstable_direct_io_unaligned_und_eof_lesen ... ok
test sealed_read_path::sstable_get_blocks_sync_qd4_und_qd1 ... ok
test seq_high_water_reopen::reopen_after_flush_and_compaction_never_reuses_sequences ... ok
test source_record::active_source_cannot_be_purged_and_unknown_is_none ... ok
test source_record::crash::snapshot_crash_at_every_write_site_keeps_source_findable ... ok
test source_record::delete_keeps_slots_findable_after_crash ... ok
test source_record::format_7_store_is_rejected_on_open ... ok
test source_record::purged_frees_slots_and_survives_clean_close ... ok
test sstable_audit::test_bloom_filter_from_bytes_hardening ... ok
test sstable_audit::test_shared_block_cache_file_replacement_no_alias_hits ... ok
test model_based_mvcc_flush::prop_model_based_mvcc_flush_simulation has been running for over 60 seconds
test sstable_audit::test_sstable_bitflip_all_byte_positions ... ok
test sstable_audit::test_sstable_btreemap_differential ... ok
test sstable_audit::test_sstable_builder_rejects_out_of_order_keys ... ok
test model_based_mvcc_flush::prop_model_based_mvcc_flush_simulation ... ok
test sstable_block_bloom_fpr::test_block_bloom_fpr_under_2_percent_on_10k_negative_keys ... ok
test sstable_format_v2_compat::test_block_bloom_fpr_measurement ... ok
test sstable_format_v2_compat::test_block_size_near_and_exceeding_u16_boundary ... ok
test sstable_format_v2_compat::test_chaos_bitflip_corruption_returns_error_no_panic ... ok
test sstable_format_v2_compat::test_sstable_v2_legacy_fixture_reading ... ok
test sstable_format_v2_compat::test_sstable_v3_multi_version_duplicate_keys_in_same_block ... ok
test sstable_format_v2_compat::test_sstable_v3_write_and_read ... ok
test sstable_format_v3_to_v4_compat::test_compaction_simulation_mixed_v3_v4_merges_to_v4 ... ok
test sstable_format_v3_to_v4_compat::test_mixed_v3_and_v4_sstables_in_same_store ... ok
test sstable_format_v3_to_v4_compat::test_v1_v2_legacy_fixture_readable ... ok
test sstable_format_v3_to_v4_compat::test_v3_fixture_multi_block_readable ... ok
test sstable_format_v5_bloom_hash::bloom_hash_ids_are_stable ... ok
test sstable_format_v5_bloom_hash::default_writer_emits_v5_and_reads_back ... ok
test sstable_format_v5_bloom_hash::unknown_or_flipped_hash_id_fails_to_open ... ok
test sstable_format_v5_bloom_hash::v4_input_is_rewritten_as_v5 ... ok
test sstable_format_v5_bloom_hash::v5_writer_crash_never_exposes_partial_table ... ok
test st_befunde::b08_prezeroed_tail_segment_after_crash_opens ... ok
test st_befunde::b08_zeroed_header_with_data_stays_fail_closed ... ok
test st_befunde::cancelled_submit_has_defined_outcome ... ok
test sstable_audit::test_sstable_truncation_all_byte_positions has been running for over 60 seconds
test st_befunde::s2_live_state_equals_replay_state ... ok
test st_befunde::st00b_read_below_flush_horizon_is_snapshot_expired ... ok
test st_befunde::st01_replay_flush_reopen_idempotent ... ok
test st_befunde::st03_committed_reports_assigned_slots ... ok
test st_befunde::st04_raw_kv_put_on_system_keys_rejected ... ok
test st_befunde::st04_two_manifests_same_doc_in_one_batch_rejected ... ok
test st_befunde::st07_double_retire_rejected ... ok
test st_befunde::st08_vector_without_fingerprint_rejected ... ok
test st_befunde::st09_cutover_next_slot_survives_reopen ... ok
test st_befunde::st10_record_key_separates_generations ... ok
test st_befunde::st13_every_collection_hnsw_snapshot_is_referenced ... ok
test sstable_audit::test_sstable_truncation_all_byte_positions ... ok
test st_befunde::st14_old_artifacts_removed_after_flush ... ok
test st_befunde::st15_wal_goes_through_configured_vfs ... ok
test st_befunde::st17_old_wal_segments_removed_after_reopen_flush ... ok
test st_befunde::st18_auto_flush_after_memtable_limit ... ok
test st_befunde::st18_auto_flush_coalesces_and_close_cancels_loop ... ok
test st_befunde::st21_applier_violation_poisons_with_own_cause ... ok
test st_befunde::st25_empty_tail_segment_after_crash_opens ... ok
test st_befunde::two_collections_keep_both_hnsw ... ok
test st_befunde::vectors_survive_close_reopen ... ok
test tenant_codec_properties::chunk_key_roundtrip_an_den_wertgrenzen ... ok
test tenant_codec_properties::decode_chunk_key_lehnt_nichtkanonische_und_verstuemmelte_schluessel_ab ... ok
test tenant_codec_properties::decode_tenant_id_lehnt_nichtkanonische_zahlen_ab ... ok
test tenant_codec_properties::prop_angenommene_chunk_keys_sind_kanonisch ... ok
test tenant_codec_properties::prop_tenant_codec_chunk_key_injective ... ok
test tenant_scoped_storage::delete_und_delete_many_treffen_nur_den_eigenen_mandanten ... ok
test tenant_scoped_storage::durchgereichte_methoden_entsprechen_dem_inneren_store ... ok
test tenant_scoped_storage::getrackte_lesevorgaenge_bleiben_im_mandanten ... ok
test tenant_scoped_storage::isolation_ueberlebt_flush_und_neustart ... ok
test tenant_scoped_storage::put_if_absent_und_put_batch_sind_je_mandant ... ok
test tenant_scoped_storage::rollback_hinterlaesst_nichts ... ok
test tenant_scoped_storage::scan_entspricht_dem_modell_fuer_alle_grenzkombinationen ... ok
test tenant_scoped_storage::scan_limit_zaehlt_nur_eigene_schluessel ... ok
test tenant_scoped_storage::scan_prefix_never_crosses_tenant_boundary ... ok
test tenant_scoped_storage::seitenweise_scans_liefern_jeden_schluessel_genau_einmal ... ok
test tenant_scoped_storage::test_snapshot_reads ... ok
test tenant_scoped_storage::test_tenant_a_cannot_read_tenant_b ... ok
test tenant_scoped_storage::test_tenant_deletion_all ... ok
test tenant_scoped_storage::verschachtelte_huellen_praefigieren_zweifach ... ok
test test_wp02_flush_mvcc_bug::test_flush_loses_old_mvcc_versions_bug ... ok
test tmp_file_naming_determinism::test_temp_file_naming_pattern_and_determinism ... ok
test tmpfs_klasse::tmpfs_mit_optin_laesst_sich_oeffnen ... ok
test tmpfs_klasse::tmpfs_wird_ohne_optin_abgelehnt ... ok
test toctou_put_if_absent::proof_put_if_absent_atomicity ... ok
test toctou_put_if_absent::proof_put_if_absent_atomicity_under_contention ... ok
test toctou_put_if_absent::proof_put_if_absent_default_trait_removed ... ok
test toctou_put_if_absent::proof_put_if_absent_sees_uncommitted_staged_write ... ok
test toctou_put_if_absent::proof_trait_default_removed ... ok
test tombstone_scan::test_scan_prefix_all_deleted_returns_empty ... ok
test tombstone_scan::test_scan_prefix_excludes_tombstones ... ok
test tombstone_scan::test_scan_prefix_excludes_tombstones_after_flush ... ok
test v0_red_store::restart_without_rebuild ... ok
test v0_red_store::t_13_restart_equivalence_after_abrupt_drop ... ok
test v0_red_store::t_scan_1_blind_scanner_must_not_mint_valid_witness ... ok
test vfs_sstable_recovery_lifecycle::test_fault_vfs_rename_failure_cleans_up_tmp ... ok
test vfs_sstable_recovery_lifecycle::test_sstable_lifecycle_on_vfs ... ok
test vfs_write_private::ersetzen_haelt_0600_und_hinterlaesst_keine_temp_datei ... ok
test vfs_write_private::private_datei_hat_modus_0600_und_inhalt ... ok

# [THERMAL] Pause bei 85.4 C >= 85.0 C

# [THERMAL] Fortgesetzt bei 77.0 C nach 5 s
test st_befunde::st14_crash_during_flush_cleanup_keeps_data has been running for over 60 seconds

# [THERMAL] Pause bei 85.2 C >= 85.0 C

# [THERMAL] Fortgesetzt bei 75.4 C nach 6 s

# [THERMAL] Pause bei 85.2 C >= 85.0 C

# [THERMAL] Fortgesetzt bei 75.8 C nach 6 s
test st_befunde::st14_crash_during_flush_cleanup_keeps_data ... ok
test wal_crash_tail::b08_crashpunkte_verlieren_nie_bestaetigte_commits has been running for over 60 seconds
test wal_crash_tail::b08_genulltes_neuestes_segment_jeder_laenge_oeffnet ... ok
test wal_crash_tail::b08_nicht_null_bytes_ohne_header_bleiben_fail_closed ... ok
test wal_crash_tail::b526_buffered_rotation_macht_das_abgeloeste_segment_dauerhaft ... ok
test wal_crash_tail::enospc_beim_anhang_im_vorgefuellten_bereich ... ok
test wal_crash_tail::enospc_beim_wachstum_des_segments ... ok
test wal_header_lost::zeroed_wal_header_with_frames_stays_fail_closed ... ok
test wal_mfw5_v0_red::v0_red_mfw5_ambiguous_tail_quarantines_instead_of_silent_drop ... ok
test wal_mfw5_v0_red::v0_red_mfw5_ambiguous_tail_under_fail_policy_errors ... ok
test wal_mfw5_v0_red::v0_red_mfw5_new_store_writes_mfw5_header ... ok
test wal_repair::repair_wal_kuerzt_abgerissenen_tail_nach_close_und_liefert_open_report ... ok
test wal_repair::repair_wal_lehnt_offene_instanz_mit_already_locked_ab ... ok
test wal_reserve::ohne_platz_fuer_reserve_oeffnet_der_store_read_only ... ok

# [THERMAL] Pause bei 85.4 C >= 85.0 C

# [THERMAL] Fortgesetzt bei 75.5 C nach 6 s
test wal_reserve::reserve_entsteht_neu_und_writes_laufen_weiter ... ok
test wal_reserve::wal_enospc_mit_reserve_wird_read_only_statt_poisoned ... ok
test wal_sync_wahl::wal_sync_waehlt_nach_dateiwachstum ... ok
test wal_systematic_crash::crash_exactly_at_fsync_after_commit_marker ... ok
test wal_systematic_crash::systematic_crash_at_every_wal_io_point ... ok
test wal_truncate_ordering::proof_concurrent_flush_and_truncate_no_panic ... ok
test wps_erase_segments::erase_document_purges_vector_and_text_segments ... ok
test wps_erase_segments::purge_flush_crash_after_manifest_before_sync_dir ... ok
test wps_erase_segments::purge_flush_crash_after_segments_before_manifest ... ok
test wps_erase_segments::seg_crash_between_manifest_and_unlink_resumes ... ok
test wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes ... FAILED
test wps_erase_segments::seg_crash_between_unlink_and_sync_dir_resumes ... ok
test wps_erase_segments::seg_lease_blocks_unlink_until_released ... ok
test wps_erase_segments::seg_rewrite_bundles_jobs_with_started_purge ... ok
test wps_erase_segments::seg_rewrite_enospc_is_pending_never_sealed ... ok
test wps_erase_segments::t_seg_4_restore_after_erase_equals_replay ... ok
test wps_erase_segments::t_seg_5_restricted_job_keeps_view_after_crash ... ok
test wps_flush_delta::crash_flush_after_manifest_before_sync_dir ... ok
test wps_flush_delta::crash_flush_after_segments_before_manifest ... ok

# [THERMAL] Pause bei 85.4 C >= 85.0 C

# [THERMAL] Fortgesetzt bei 77.0 C nach 5 s

# [THERMAL] Pause bei 85.2 C >= 85.0 C

# [THERMAL] Fortgesetzt bei 77.0 C nach 5 s
test wps_flush_delta::t_flush_1_flush_cost_scales_with_delta has been running for over 60 seconds

# [THERMAL] Pause bei 85.2 C >= 85.0 C

# [THERMAL] Fortgesetzt bei 75.4 C nach 6 s

# [THERMAL] Pause bei 85.5 C >= 85.0 C

# [THERMAL] Fortgesetzt bei 75.6 C nach 6 s

# [THERMAL] Pause bei 85.0 C >= 85.0 C

# [THERMAL] Fortgesetzt bei 76.9 C nach 5 s

# [THERMAL] Pause bei 85.1 C >= 85.0 C

# [THERMAL] Fortgesetzt bei 76.9 C nach 5 s
test wps_flush_delta::t_flush_1_flush_cost_scales_with_delta ... ok
test wps_flush_delta::t_flush_2_chain_merge_keeps_chain_le_8 ... ok
test wps_segment_lifecycle::t_apply_3_replay_over_budget_flushes_or_errors ... ok
test wps_segment_lifecycle::t_enc_1_encrypted_store_segments_contain_no_plaintext_terms ... ok
test wps_segment_lifecycle::t_gate_1_gated_slot_has_no_payload_in_segment ... ok
test wps_segment_lifecycle::t_gc_1_data_dir_bounded_after_n_flushes ... ok
test wps_segment_lifecycle::t_inv_1_data_dir_inventory_cleans_orphan_derived_files ... ok
test wps_segment_lifecycle::t_inv_1_open_removes_wal_segments_below_checkpoint ... ok
test wps_segment_lifecycle::t_inv_1_open_reports_quarantine_files ... ok
test wps_segment_lifecycle::t_seg_1_reopen_restores_views_from_segments ... ok
test wps_segment_lifecycle::t_seg_2_no_double_apply_after_restore ... ok
test wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error ... FAILED
test wps_wal_hot_path::t_wal_1_one_fsync_per_batch_one_open_per_segment ... ok
```

## `stress__engine__par_1` - SKIPPED

Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f)

```
SKIPPED: Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f)
```

## `stress__engine__t1_2` - SKIPPED

Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f)

```
SKIPPED: Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f)
```

## `stress__engine__t2n_3` - SKIPPED

Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f)

```
SKIPPED: Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f)
```

## `stress__engine__par_4` - SKIPPED

Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f)

```
SKIPPED: Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f)
```

## `stress__engine__t1_5` - SKIPPED

Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f)

```
SKIPPED: Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f)
```

## `stress__engine__t2n_6` - SKIPPED

Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f)

```
SKIPPED: Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f)
```

## `stress_doc__engine` - SKIPPED

Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f)

```
SKIPPED: Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f)
```

## `stress__vector__par_1` - SKIPPED

Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__vector__t1_2` - SKIPPED

Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__vector__t2n_3` - SKIPPED

Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__vector__par_4` - SKIPPED

Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__vector__t1_5` - SKIPPED

Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__vector__t2n_6` - SKIPPED

Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress_doc__vector` - SKIPPED

Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__mcp__par_1` - SKIPPED

Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__mcp__t1_2` - SKIPPED

Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__mcp__t2n_3` - SKIPPED

Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__mcp__par_4` - SKIPPED

Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__mcp__t1_5` - SKIPPED

Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__mcp__t2n_6` - SKIPPED

Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress_doc__mcp` - SKIPPED

Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__cli__par_1` - SKIPPED

Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__cli__t1_2` - SKIPPED

Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__cli__t2n_3` - SKIPPED

Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress_doc__cli` - SKIPPED

Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__contextra__par_1` - SKIPPED

Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__contextra__t1_2` - SKIPPED

Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__contextra__t2n_3` - SKIPPED

Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress_doc__contextra` - SKIPPED

Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__bench__par_1` - SKIPPED

Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__bench__t1_2` - SKIPPED

Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__bench__t2n_3` - SKIPPED

Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress_doc__bench` - SKIPPED

Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__e2e__par_1` - SKIPPED

Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt)

```
SKIPPED: Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt)
```

## `stress__e2e__t1_2` - SKIPPED

Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt)

```
SKIPPED: Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt)
```

## `stress__e2e__t2n_3` - SKIPPED

Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt)

```
SKIPPED: Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt)
```

## `stress_doc__e2e` - SKIPPED

Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt)

```
SKIPPED: Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt)
```

## `stress__storebench__par_1` - SKIPPED

Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__storebench__t1_2` - SKIPPED

Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress__storebench__t2n_3` - SKIPPED

Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `stress_doc__storebench` - SKIPPED

Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)

```
SKIPPED: Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError)
```

## `bench__bench__competitive_kv` - SKIPPED

Voraussetzung `build__bench__competitive_kv` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )

```
SKIPPED: Voraussetzung `build__bench__competitive_kv` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )
```

## `bench__bench__engine_core_bench` - SKIPPED

Voraussetzung `build__bench__engine_core_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )

```
SKIPPED: Voraussetzung `build__bench__engine_core_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )
```

## `bench__vector__acorn_vs_post_filter` - SKIPPED

Voraussetzung `build__vector__acorn_vs_post_filter` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )

```
SKIPPED: Voraussetzung `build__vector__acorn_vs_post_filter` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )
```

## `bench__vector__distance_bench` - SKIPPED

Voraussetzung `build__vector__distance_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )

```
SKIPPED: Voraussetzung `build__vector__distance_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )
```

## `bench__vector__distance_nan_impact_bench` - SKIPPED

Voraussetzung `build__vector__distance_nan_impact_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )

```
SKIPPED: Voraussetzung `build__vector__distance_nan_impact_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )
```

## `bench__vector__hnsw_bench` - SKIPPED

Voraussetzung `build__vector__hnsw_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )

```
SKIPPED: Voraussetzung `build__vector__hnsw_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )
```

## `bench__vector__hnsw_insert_bench` - SKIPPED

Voraussetzung `build__vector__hnsw_insert_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )

```
SKIPPED: Voraussetzung `build__vector__hnsw_insert_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )
```

## `bench__vector__sq8_bench` - SKIPPED

Voraussetzung `build__vector__sq8_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )

```
SKIPPED: Voraussetzung `build__vector__sq8_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )
```

## `harness_cli_probe` - SKIPPED

Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )

```
SKIPPED: Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )
```

## `harness_synthetisch` - SKIPPED

Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)

```
SKIPPED: Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)
```

## `harness_bm25_de_mini` - SKIPPED

Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)

```
SKIPPED: Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)
```

## `harness_ann_synthetisch` - SKIPPED

Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)

```
SKIPPED: Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)
```

## `harness_scale__2000` - SKIPPED

Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)

```
SKIPPED: Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)
```

## `harness_scale__10000` - SKIPPED

Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)

```
SKIPPED: Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)
```

## `harness_scale__30000` - SKIPPED

Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)

```
SKIPPED: Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)
```

## `harness_r1_measure` - SKIPPED

Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)

```
SKIPPED: Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)
```

## `harness_r1_measure_wal_rest` - SKIPPED

Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)

```
SKIPPED: Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For)
```

## `harness_storebench` - SKIPPED

Voraussetzung `storebench_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )

```
SKIPPED: Voraussetzung `storebench_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )
```

## `loom__testkit` - SKIPPED

LUECKE: keine Loom-Modelle (kein tests/loom_*.rs, kein `loom::model` in src); Concurrency nur per Stress/TSan

```
LUECKE: keine Loom-Modelle (kein tests/loom_*.rs, kein `loom::model` in src); Concurrency nur per Stress/TSan
```

## `e2e_acceptance` - SKIPPED

Voraussetzung `e2e_release_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )

```
SKIPPED: Voraussetzung `e2e_release_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` | error[E0599]: no variant or )
```

