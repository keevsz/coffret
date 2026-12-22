fn main() {
    // Sin esto, cambiar el icono no vuelve a compilar y se queda el antiguo.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build();
}
