//! The folders a failed write leaves.

use super::*;

#[test]
fn a_failed_write_removes_the_folders_it_made() {
    let dir = tempfile::tempdir().expect("tempdir");
    let world = dir.path().join("world");
    fs::create_dir(&world).expect("mkdir");
    fs::write(dir.path().join("file"), b"").expect("write");
    let namespace = Namespace::new(DEFAULT_NAMESPACE).expect("valid");
    let plan = |name: &str, target: PathBuf| Planned {
        entry: Entry::Structure(StructureId::new(&namespace, name).expect("valid")),
        bytes: b"structure".to_vec(),
        target,
        replacing: false,
    };
    let made = world.join("generated").join("minecraft").join("structures");
    let planned = [
        plan("a", made.join("a.nbt")),
        plan("b", dir.path().join("file").join("b.nbt")),
    ];
    assert_eq!(write(&planned, &world), ExitCode::from(REFUSED));
    assert_eq!(
        fs::read_dir(&world).expect("read").count(),
        0,
        "{:?}",
        fs::read_dir(&world).expect("read").collect::<Vec<_>>()
    );
}
