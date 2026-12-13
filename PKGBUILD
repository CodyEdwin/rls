pkgname=rls
pkgver=0.1.0
pkgrel=1
pkgdesc="ls with Nerd Font icons, colors, long format and a tree view"
arch=('any')
url="https://github.com/CodyEdwin/rls"
license=('MIT')
depends=('python')
source=("$pkgname")
sha256sums=('SKIP')

package() {
    install -Dm755 "$srcdir/$pkgname" "$pkgdir/usr/bin/$pkgname"
    install -Dm644 "$srcdir/LICENSE" "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
    install -Dm644 "$srcdir/rls.1" "$pkgdir/usr/share/man/man1/rls.1"
}
