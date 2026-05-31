Setting build-dir in .cargo/config.toml prevent using cargo command in build.rs

```shell
>  cargo build
   Compiling cargo-build-generated v0.1.0 (/Users/__/work/cargo-build-generated)
    Building [========>                    ] 1/3: cargo-build-generated(build)
```

And it's halt in deadlock.


Clearing build-dir - fixes the problem.


structure:
- generated_tmpl - template for generated crate
- build.rs - script that copies template into OUT_DIR and run cargo build in it