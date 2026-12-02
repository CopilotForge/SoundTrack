fn main() {
  #[cfg(windows)]
  {
    println!("cargo:rerun-if-changed=windows.rc");
    println!("cargo:rerun-if-changed=icons/icon.ico");
    embed_resource::compile("windows.rc", embed_resource::NONE)
      .manifest_optional()
      .expect("embed SoundTrack icon");
  }
}
