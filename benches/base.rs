use std::{
    io::Cursor,
    sync::LazyLock,
};

use clipvault::{
    cli::{
        GetDelArgs,
        ListArgs,
        StoreArgs,
    },
    commands::{
        get,
        list,
        store,
    },
    defaults,
};
#[cfg(feature = "bench_mem")]
use divan::AllocProfiler;
use divan::Bencher;
use tempfile::NamedTempFile;
#[cfg(feature = "bench_mem")]
#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

/// Get temporary file for DB.
fn get_temp() -> NamedTempFile {
    NamedTempFile::new().expect("couldn't create tempfile")
}

static DB: LazyLock<NamedTempFile> = LazyLock::new(|| {
    let db = get_temp();
    let mut bytes = Vec::with_capacity(defaults::MAX_ENTRIES);
    for _ in 0..defaults::MAX_ENTRIES {
        bytes.push(b'1');
        let args = StoreArgs::default();
        store::execute_with_source(db.path(), args, Cursor::new(&bytes)).expect("failed to store");
    }
    db
});

#[divan::bench(args = [1, 10, 100, 10_000, 100_000, 1_000_000], sample_size=10)]
fn store(bencher: Bencher, n: usize) {
    let db = get_temp();
    let args = StoreArgs::default();
    let bytes = "0".repeat(n).into_bytes();

    bencher.bench_local(|| {
        store::execute_with_source(db.path(), args.clone(), Cursor::new(&bytes))
            .expect("failed to store");
    })
}

#[divan::bench(args = [1, 5, 10, 25, 50, 100, 1000], sample_size=10)]
fn list(bencher: Bencher, n: usize) {
    let path_db = DB.path();
    let args = ListArgs {
        max_preview_width: n,
        ..Default::default()
    };

    bencher.bench_local(|| {
        list::execute_without_output(path_db, args.clone()).expect("failed to list");
    })
}

#[divan::bench(args = [-100000, -1, 0, 1, 100000], sample_size=100)]
fn get(bencher: Bencher, n: isize) {
    let path_db = DB.path();
    let args = GetDelArgs {
        input: String::new(),
        index: Some(n),
    };

    bencher.bench_local(|| {
        get::execute_without_output(path_db, args.clone()).expect("failed to get");
    });
}

fn main() {
    divan::main();
}
