//! Operations on dense pages, signal channels and sample grids.
use super::{count, vector, Result, M, MAX, V, Z};
use crate::{arrays::volume, fourier::axis};
use std::f64::consts::TAU;

mod pages;
mod rates;
mod spectral;
#[cfg(test)]
mod tests;
mod waves;

pub(crate) fn supports(name: &str) -> bool {
    matches!(
        name,
        "pagemtimes"
            | "pagetranspose"
            | "pagectranspose"
            | "upsample"
            | "downsample"
            | "convmtx"
            | "upfirdn"
            | "fftfilt"
            | "goertzel"
            | "czt"
            | "square"
            | "sawtooth"
            | "rectpuls"
            | "tripuls"
            | "chirp"
    )
}

pub(crate) fn call(name: &str, args: Vec<V>) -> Result<V> {
    match (name, args.len()) {
        ("pagemtimes", 2 | 4) => pages::multiply(&args),
        ("pagetranspose" | "pagectranspose", 1) => {
            pages::transpose(&args[0], name == "pagectranspose")
        }
        ("upsample" | "downsample", 2 | 3) => rates::sample(&args, name == "upsample"),
        ("convmtx", 2) => rates::convmtx(&args),
        ("fftfilt", 2 | 3) | ("upfirdn", 2..=4) => rates::filter(&args, name == "fftfilt"),
        ("goertzel", 1..=3) | ("czt", 1..=4) => spectral::transform(&args, name == "czt"),
        ("square" | "sawtooth" | "rectpuls", 1 | 2) | ("tripuls", 1..=3) | ("chirp", 4..=8) => {
            waves::generate(name, args)
        }
        _ => Err(format!("Signature incorrecte pour {name}")),
    }
}

fn numeric(x: &V) -> Result<&M> {
    match x {
        V::Num(m) | V::Tensor(_, m) => Ok(m),
        _ => Err("Tableau numérique attendu".into()),
    }
}

fn integer(arg: &V) -> Result<usize> {
    count(arg.clone().number()?)
}

fn check_work(outputs: usize, steps: usize) -> Result<()> {
    if outputs > 50_000_000 / steps.max(1) {
        return Err("Budget de calcul dépassé".into());
    }
    Ok(())
}
