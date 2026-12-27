// TODO: Implement the `From` trait for the `WrappingU32` type to make `example` compile.

pub struct WrappingU32 {
    value: u32,
}

// fn from(value: T) -> Self — no tiene &self. Es una función asociada (no un método). Se llama como WrappingU32::from(42), no como algo.from(...).
// No hay &self porque from construye un valor nuevo, no transforma uno existente.
// : Sized en el trait significa que el tipo que implementa From debe ser Sized. WrappingU32 lo es (tiene un campo u32, tamaño fijo 4 bytes).
// T es un parámetro de tipo del trait, no del método. Por eso From es un trait "genérico sobre el origen": puedes implementarlo varias veces para distintos orígenes (From<u32>, From<i32>, From<&str>, etc.).
impl From<u32> for WrappingU32 {
    fn from(value: u32) -> Self {
        // WrappingU32 { value: value }
        WrappingU32 { value } // cuando el nombre de la variable coincide con el del
    }
}

fn example() {
    let wrapping: WrappingU32 = 42.into();
    let wrapping = WrappingU32::from(42);
}
