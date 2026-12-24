fn main() {
    // SQLx embeds this directory. New files must invalidate a reused Cargo target cache.
    println!("cargo:rerun-if-changed=migrations");
}
