# Maintainer: measles <1mesles1@https://github.com/1mesles1>
pkgname=stargrep
pkgver=0.3.5
pkgrel=1
pkgdesc="Turn-based open-world space RPG for pure Linux TTY with subpixel graphics"
arch=('x86_64')
url="https://github.com/1mesles1/stargrep"
license=('GPL3')
depends=('gcc-libs')
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz::$url/archive/refs/tags/v$pkgver.tar.gz")
sha256sums=('d97d58aa5cc3cf04ce6b4ec767cc347afee0d7e1b06b56c615e9ba7a8ff113f9')

prepare() {
    cd "$pkgname-$pkgver"
    export RUSTUP_TOOLCHAIN=stable
    cargo fetch --locked --target "$(rustc -vV | sed -n 's/host: //p')"
}

build() {
    cd "$pkgname-$pkgver"
    export RUSTUP_TOOLCHAIN=stable
    export CARGO_TARGET_DIR=target
    cargo build --frozen --release
}

package() {
    cd "$pkgname-$pkgver"
    install -Dm0755 -t "$pkgdir/usr/bin/" "target/release/$pkgname"
    install -Dm0644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
    install -Dm0644 README.md "$pkgdir/usr/share/doc/$pkgname/README.md"
}
