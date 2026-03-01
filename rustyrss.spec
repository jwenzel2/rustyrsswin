Name:           rustyrss
Version:        0.1.5
Release:        6%{?dist}
Summary:        A GTK4/libadwaita RSS reader

License:        MIT
URL:            https://github.com/rustyrss/rustyrss

%description
RustyRSS is a GTK4/libadwaita RSS reader that supports direct RSS/Atom feeds,
GReader API (FreshRSS), and Fever API. Articles display in a newspaper-like
card grid with a detail view and "Open in Browser" support.

%install
mkdir -p %{buildroot}%{_bindir}
mkdir -p %{buildroot}%{_datadir}/applications
mkdir -p %{buildroot}%{_datadir}/icons/hicolor/48x48/apps
mkdir -p %{buildroot}%{_datadir}/icons/hicolor/128x128/apps
mkdir -p %{buildroot}%{_datadir}/icons/hicolor/256x256/apps

install -m 755 %{_sourcedir}/rustyrss %{buildroot}%{_bindir}/rustyrss
install -m 644 %{_sourcedir}/com.rustyrss.app.desktop %{buildroot}%{_datadir}/applications/com.rustyrss.app.desktop
install -m 644 %{_sourcedir}/rustyrss-48.png %{buildroot}%{_datadir}/icons/hicolor/48x48/apps/rustyrss.png
install -m 644 %{_sourcedir}/rustyrss-128.png %{buildroot}%{_datadir}/icons/hicolor/128x128/apps/rustyrss.png
install -m 644 %{_sourcedir}/rustyrss-256.png %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/rustyrss.png

%post
/usr/bin/gtk-update-icon-cache -f -t %{_datadir}/icons/hicolor &>/dev/null || :

%postun
/usr/bin/gtk-update-icon-cache -f -t %{_datadir}/icons/hicolor &>/dev/null || :

%files
%{_bindir}/rustyrss
%{_datadir}/applications/com.rustyrss.app.desktop
%{_datadir}/icons/hicolor/48x48/apps/rustyrss.png
%{_datadir}/icons/hicolor/128x128/apps/rustyrss.png
%{_datadir}/icons/hicolor/256x256/apps/rustyrss.png

%changelog
* Thu Feb 12 2026 RustyRSS Developers <noreply@example.com> - 0.1.5-6
- Fix search bar placement and click-to-clear behavior.
