use wasm_transferable::Transferable;

#[derive(Transferable)]
#[transferable(ser, des)]
enum EmptyEnum {}

fn main() {}