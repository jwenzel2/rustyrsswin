# Maintainer: RustyRSS Developers <noreply@example.com>
pkgname=rustyrss
pkgver=0.1.6
pkgrel=1
pkgdesc="A GTK4/libadwaita RSS reader supporting RSS/Atom, GReader, and Fever APIs"
arch=('x86_64')
url="https://github.com/rustyrss/rustyrss"
license=('MIT')
depends=('gtk4' 'libadwaita' 'webkitgtk-6.0')
source=()
sha256sums=()

package() {
    cd "$startdir"
    install -Dm755 "target/release/$pkgname" "$pkgdir/usr/bin/$pkgname"
    install -Dm644 "com.rustyrss.app.desktop" \
        "$pkgdir/usr/share/applications/com.rustyrss.app.desktop"
    install -Dm644 "icon.png" "$pkgdir/usr/share/icons/hicolor/256x256/apps/$pkgname.png"
    install -Dm644 "icon.png" "$pkgdir/usr/share/icons/hicolor/128x128/apps/$pkgname.png"
    install -Dm644 "icon.png" "$pkgdir/usr/share/icons/hicolor/48x48/apps/$pkgname.png"
}
