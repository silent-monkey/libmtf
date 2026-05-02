build-gen:
    cmake -B csrc/build -S csrc
    cmake --build csrc/build

build-dump:
    cd rust && cargo build

build: build-gen build-dump

gen: build-gen
    @mkdir -p tests
    csrc/build/generate minimal tests/minimal.mtf
    csrc/build/generate with-pad tests/with-pad.mtf
    csrc/build/generate full tests/full.mtf

update-golden: gen build-dump
    @mkdir -p tests/golden
    rust/target/debug/mtf-tool dump tests/minimal.mtf -o tests/golden/minimal.yaml
    rust/target/debug/mtf-tool dump tests/with-pad.mtf -o tests/golden/with-pad.yaml
    rust/target/debug/mtf-tool dump tests/full.mtf -o tests/golden/full.yaml

test: gen build-dump
    @echo "=== minimal.mtf ==="
    @rust/target/debug/mtf-tool dump tests/minimal.mtf | diff - tests/golden/minimal.yaml
    @echo "=== with-pad.mtf ==="
    @rust/target/debug/mtf-tool dump tests/with-pad.mtf | diff - tests/golden/with-pad.yaml
    @echo "=== full.mtf ==="
    @rust/target/debug/mtf-tool dump tests/full.mtf | diff - tests/golden/full.yaml
    @echo "All tests passed"

default: test
