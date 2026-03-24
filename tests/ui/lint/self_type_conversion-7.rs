#![deny(self_type_conversion)]
//@ edition:2024

#[cfg(any(target_arch = "avr", target_arch = "msp430"))]
mod b {
    mod foo {
        pub type Int = i32;
    }
    mod bar {
        pub type Float = f64;
    }

    mod qux {
        pub type Trigger = u64;
    }

    pub use self::bar::Float;
    pub use self::foo::Int;
    pub use self::qux::Trigger;

    pub fn baz() {
        // All these don't trigger the lint because the enclosing mod is cfg'd out.
        let x: Int = 1;
        let _: i32 = x.into();
        let y: Float = 1.;
        let _: f64 = y.into();
        let z: Trigger = 1;
        let _: u64 = z.into();

        let x: Option<Int> = Some(1);
        let _: Option<i32> = x.map(Into::into);
        let y: Option<Float> = Some(1.);
        let _: Option<f64> = y.map(Into::into);
        let z: Option<Trigger> = Some(1);
        let _: Option<u64> = z.map(Into::into);

        let x: Result<Int, ()> = Ok(1);
        let _: Result<i32, ()> = x.map(Into::into);
        let y: Result<Float, ()> = Ok(1.);
        let _: Result<f64, ()> = y.map(Into::into);
        let z: Result<Trigger, ()> = Ok(1);
        let _: Result<u64, ()> = z.map(Into::into);

        let x: Result<(), Int> = Err(1);
        let _: Result<(), i32> = x.map_err(Into::into);
        let y: Result<(), Float> = Err(1.);
        let _: Result<(), f64> = y.map_err(Into::into);
        let z: Result<(), Trigger> = Err(1);
        let _: Result<(), u64> = z.map_err(Into::into);
    }
}

#[cfg(not(any(target_arch = "avr", target_arch = "msp430")))]
mod b {
    mod foo {
        pub type Int = i32;
    }
    mod bar {
        pub type Float = f64;
    }

    mod qux {
        pub type Trigger = u64;
    }

    pub use self::bar::Float;
    pub use self::foo::Int;
    pub use self::qux::Trigger;

    pub fn baz() {
        // All these *should* complain because the cfg is on the same mod enclosing the uses, so
        // they are indeed uselses conversions.
        let x: Int = 1;
        let _: i32 = x.into(); //~ ERROR: useless conversion
        let y: Float = 1.;
        let _: f64 = y.into(); //~ ERROR: useless conversion
        let z: Trigger = 1;
        let _: u64 = z.into(); //~ ERROR: useless conversion

        let x: Option<Int> = Some(1);
        let _: Option<i32> = x.map(Into::into); //~ ERROR: useless conversion
        let y: Option<Float> = Some(1.);
        let _: Option<f64> = y.map(Into::into); //~ ERROR: useless conversion
        let z: Option<Trigger> = Some(1);
        let _: Option<u64> = z.map(Into::into); //~ ERROR: useless conversion

        let x: Result<Int, ()> = Ok(1);
        let _: Result<i32, ()> = x.map(Into::into); //~ ERROR: useless conversion
        let y: Result<Float, ()> = Ok(1.);
        let _: Result<f64, ()> = y.map(Into::into); //~ ERROR: useless conversion
        let z: Result<Trigger, ()> = Ok(1);
        let _: Result<u64, ()> = z.map(Into::into); //~ ERROR: useless conversion

        let x: Result<(), Int> = Err(1);
        let _: Result<(), i32> = x.map_err(Into::into); //~ ERROR: useless conversion
        let y: Result<(), Float> = Err(1.);
        let _: Result<(), f64> = y.map_err(Into::into); //~ ERROR: useless conversion
        let z: Result<(), Trigger> = Err(1);
        let _: Result<(), u64> = z.map_err(Into::into); //~ ERROR: useless conversion
    }
}

use b::{Int, Float, Trigger};

fn main() {
    // These *should not* complain, as the mod we're importing types from is marked with cfg.
    let x: Int = 1;
    let _: i32 = x.into(); //~ ERROR: useless conversion
    let y: Float = 1.;
    let _: f64 = y.into(); //~ ERROR: useless conversion
    let z: Trigger = 1;
    let _: u64 = z.into(); //~ ERROR: useless conversion

    let x: Option<Int> = Some(1);
    let _: Option<i32> = x.map(Into::into); //~ ERROR: useless conversion
    let y: Option<Float> = Some(1.);
    let _: Option<f64> = y.map(Into::into); //~ ERROR: useless conversion
    let z: Option<Trigger> = Some(1);
    let _: Option<u64> = z.map(Into::into); //~ ERROR: useless conversion

    let x: Result<Int, ()> = Ok(1);
    let _: Result<i32, ()> = x.map(Into::into); //~ ERROR: useless conversion
    let y: Result<Float, ()> = Ok(1.);
    let _: Result<f64, ()> = y.map(Into::into); //~ ERROR: useless conversion
    let z: Result<Trigger, ()> = Ok(1);
    let _: Result<u64, ()> = z.map(Into::into); //~ ERROR: useless conversion

    let x: Result<(), Int> = Err(1);
    let _: Result<(), i32> = x.map_err(Into::into); //~ ERROR: useless conversion
    let y: Result<(), Float> = Err(1.);
    let _: Result<(), f64> = y.map_err(Into::into); //~ ERROR: useless conversion
    let z: Result<(), Trigger> = Err(1);
    let _: Result<(), u64> = z.map_err(Into::into); //~ ERROR: useless conversion
}
