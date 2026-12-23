# Changelog

## 0.3.1

- New app icon: the UwUStatus sticker (a status page with uptime bars and a green check) as favicon, PWA icon and in front of the wordmark.
- Web app on `@uwusuite/design` 2.12.1.
- Image: Nyu's poses come from the now public Nyu repository without a token; a release build fails instead of shipping without Nyu.

## 0.3.0

- Status pages: optional footer links to a legal notice and a privacy policy, set per page in the editor (http/https only). The satellite's emergency page takes them from `[emergency] imprint_url` and `privacy_url` in `satellite.toml`.

## 0.2.1

- Accessibility: the notification history table announces its column headers correctly.
- Forms: error and hint texts are linked to their fields by `@uwusuite/design` itself; fields with an error get the red border.
- Web app on `@uwusuite/design` 1.16.0 (focus ring visible in high contrast mode, dialogs start focus on the first field, menus close on Tab, toasts pause on hover/focus).

## 0.2.0

- Motion (subtle, off under reduced motion): the app uncovers itself from the logo once after signing in, the active sidebar entry slides as one pill, pages fade in, the overview counters and a monitor's uptime count up and its fact tiles come in one after the other.
- Public status pages: the cards come in one after the other on load (CSS only, off under reduced motion).
- Web app on `@uwusuite/design` 1.15.0.

## 0.1.0

First release.

- Server (`uwustatus`): SQLite with migrations, scheduler, state machine with retries, quorum per monitor (one/majority/all locations), parent monitors, reminders, mute, maintenance windows (one-off and recurring), retention and rollups set in the UI.
- Checks: HTTP(S) with keyword, JSON path and certificate expiry, TCP, ping, DNS, SMTP/IMAP with STARTTLS certificate, push/heartbeat, Docker via socket proxy, UwUSuite `/healthz`.
- Alerts: SMTP, webhook, ntfy, Gotify, Pushover, Discord, Telegram; send log per channel.
- Status pages: several per instance with their own domains, automatic public incidents, updates, maintenance, 90-day bars, RSS/Atom, Nyu mood; no cookies, no third-party resources.
- API: read API with tokens, SVG badges, Prometheus `/metrics`.
- Satellites (`uwustatus-satellite`): external checks over a QUIC tunnel with fingerprint pinning and `uwusat1…` pairing codes; dead-man alert and emergency status page when the main instance is gone. systemd unit and install script under `deploy/satellite/`.
- Sign-in via UwUAuth (OIDC) and a local admin (Argon2 password, optional TOTP).
- Web app (German/English, PWA) with dashboard, monitors, channels, status pages, incidents, maintenance, satellites, API tokens and settings.
- Optional separate public listener (`UWUSTATUS_PUBLIC_BIND`) that never serves the admin app.
- Container image for amd64 and arm64 on ghcr.io; satellite binaries for amd64 and arm64 attached to the release.
