//! The macro that defines a row and its columns together.

/// Defines a row struct and a struct of its columns, one `Vec` for each field of the row, and
/// implements [`Columns`](crate::table::Columns) for the columns.
///
/// ```
/// use tenure_core::table::Table;
///
/// tenure_core::columns! {
///     /// A well.
///     pub struct WellRow in WellColumns {
///         /// Its depth, in decimetres.
///         pub depth: u32,
///         /// Its name.
///         pub name: String,
///     }
/// }
///
/// struct Well;
/// let mut wells = Table::<Well, WellColumns>::new();
/// let well = wells.insert(WellRow { depth: 80, name: "Market Well".to_owned() });
/// assert_eq!(wells.columns().depth[well.slot()], 80);
/// ```
#[macro_export]
macro_rules! columns {
    (
        $(#[$row_meta:meta])*
        pub struct $row:ident in $columns:ident {
            $($(#[$field_meta:meta])* pub $field:ident: $ty:ty,)+
        }
    ) => {
        $(#[$row_meta])*
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $row {
            $($(#[$field_meta])* pub $field: $ty,)+
        }

        #[doc = concat!("The columns of a table of [`", stringify!($row), "`]s, one for each field.")]
        #[derive(Clone, Debug, Default)]
        pub struct $columns {
            $(#[doc = concat!("Each row's `", stringify!($field), "`.")] pub $field: Vec<$ty>,)+
        }

        impl $crate::table::Columns for $columns {
            type Row = $row;

            fn put(&mut self, slot: usize, row: $row) {
                $(
                    if slot == self.$field.len() {
                        self.$field.push(row.$field);
                    } else {
                        self.$field[slot] = row.$field;
                    }
                )+
            }

            fn row(&self, slot: usize) -> $row {
                $row { $($field: self.$field[slot].clone(),)+ }
            }

            fn gather(&mut self, order: &[usize]) {
                $(
                    self.$field = order.iter().map(|&slot| self.$field[slot].clone()).collect();
                )+
            }
        }
    };
}
