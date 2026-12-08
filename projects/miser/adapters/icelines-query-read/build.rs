fn main() {
    println!("cargo::rustc-check-cfg=cfg(miser_core_read)");
    println!("cargo::rustc-check-cfg=cfg(miser_query_read)");
    println!("cargo::rustc-cfg=miser_core_read");
    println!("cargo::rustc-cfg=miser_query_read");
}
