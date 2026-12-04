use ggen::error::Code;
use ggen::server::uploads::Uploads;
use sha2::{Digest, Sha256};
use std::io::Read;

#[test]
fn duplicate_upload_does_not_read_body_or_change_metadata() {
    struct Unreadable;
    impl Read for Unreadable {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            panic!("duplicate read")
        }
    }
    let store = Uploads::new().unwrap();
    let bytes = b"upload bytes";
    let id = format!("sha256:{:x}", Sha256::digest(bytes));
    assert_eq!(
        store.put(&id, "image/png", &b"other"[..]).unwrap_err().code,
        Code::InputInvalid
    );
    assert!(store.metadata(&id).is_none());
    let original = store.put(&id, "image/png", &bytes[..]).unwrap();
    assert_eq!(store.put(&id, "audio/wav", Unreadable).unwrap(), original);
    assert_eq!(std::fs::read(store.path(&id).unwrap()).unwrap(), bytes);
}
