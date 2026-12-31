pkgname=rls
pkgver=0.3.0
pkgrel=1
pkgdesc="ls with Nerd Font icons, colors, long format and a tree view"
arch=('x86_64' 'aarch64')
url="https://github.com/CodyEdwin/rls"
license=('MIT')
depends=()
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz::$url/archive/refs/tags/v$pkgver.tar.gz")
sha256sums=('SKIP')

build() {
    cd "$pkgname-$pkgver"
    cargo build --release --locked
}

package() {
    cd "$pkgname-$pkgver"
    install -Dm755 target/release/$pkgname "$pkgdir/usr/bin/$pkgname"
    install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
    install -Dm644 rls.1 "$pkgdir/usr/share/man/man1/rls.1"
}
