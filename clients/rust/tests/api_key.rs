mod support;

use ggen_rs::{Code, GGen};
use support::{Dirs, code};

#[test]
fn the_callers_api_key_is_not_passed_on() {
    // SAFETY: this test binary has no other test, and no thread runs yet.
    unsafe { std::env::set_var("GGEN_API_KEY", "secret") };
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut dirs = Dirs::default();
        let open = dirs.fake().serve().await.unwrap();
        let ggen = GGen::builder()
            .binary_dir(dirs.binary_dir())
            .url(open.url())
            .open()
            .await
            .unwrap();
        ggen.close().await;
        open.close().await;
        let keyed = dirs.fake().api_key("secret").serve().await.unwrap();
        let unkeyed = GGen::builder()
            .binary_dir(dirs.binary_dir())
            .url(keyed.url())
            .open()
            .await;
        code(unkeyed, Code::Unauthorized);
        keyed.close().await;
    });
}
