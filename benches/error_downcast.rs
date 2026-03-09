use anyhow::{Context, Error};
use std::io;
use thiserror::Error as ThisError;

fn main() {
    divan::main();
}

// Define a custom error type
#[derive(Debug, ThisError)]
#[error("Custom error: {message}")]
struct CustomError {
    message: String,
}

// Helper to create errors
fn make_io_error() -> Error {
    io::Error::new(io::ErrorKind::NotFound, "file not found").into()
}

fn make_error_with_context() -> Error {
    let err: Error = make_io_error();
    match Err::<(), _>(err).context("First context") {
        Err(e) => match Err::<(), _>(e).context("Second context") {
            Err(e2) => e2,
            _ => unreachable!(),
        },
        _ => unreachable!(),
    }
}

// Same logical chain but using 2 allocations instead of 3:
// First context wraps io::Error directly (construct_from_context path = 1 alloc)
// Second context wraps anyhow::Error (= 2nd alloc)
// vs original: io::Error->anyhow (1 alloc) + context1 (2nd alloc) + context2 (3rd alloc)
fn make_error_with_context_2alloc() -> Error {
    let err = io::Error::new(io::ErrorKind::NotFound, "file not found");
    match Err::<(), _>(err).context("First context") {
        Err(e) => match Err::<(), _>(e).context("Second context") {
            Err(e2) => e2,
            _ => unreachable!(),
        },
        _ => unreachable!(),
    }
}

// Benchmark downcasting
#[divan::bench]
fn downcast_ref_success() {
    let err = make_io_error();
    divan::black_box(err.downcast_ref::<io::Error>());
}

#[divan::bench]
fn downcast_ref_failure() {
    let err = make_io_error();
    divan::black_box(err.downcast_ref::<CustomError>());
}

#[divan::bench]
fn downcast_mut_success() {
    let mut err = make_io_error();
    divan::black_box(err.downcast_mut::<io::Error>());
}

#[divan::bench]
fn downcast_value_success() {
    let err = make_io_error();
    let _ = divan::black_box(err.downcast::<io::Error>());
}

// Benchmark downcasting through context layers
#[divan::bench]
fn downcast_through_context() {
    let err = make_error_with_context();
    divan::black_box(err.downcast_ref::<io::Error>());
}

// Benchmark chain iteration
#[divan::bench]
fn iterate_error_chain() {
    let err = make_error_with_context();

    for cause in err.chain() {
        divan::black_box(cause);
    }
}

// Benchmark root_cause access
#[divan::bench]
fn access_root_cause() {
    let err = make_error_with_context();
    divan::black_box(err.root_cause());
}

// Same as access_root_cause but with 2 allocations instead of 3
// Measures whether reducing allocation count improves simulation performance
#[divan::bench]
fn access_root_cause_2alloc() {
    let err = make_error_with_context_2alloc();
    divan::black_box(err.root_cause());
}

// Benchmark is test
#[divan::bench]
fn check_is_type() {
    let err = make_io_error();
    divan::black_box(err.is::<io::Error>());
    divan::black_box(err.is::<CustomError>());
}
