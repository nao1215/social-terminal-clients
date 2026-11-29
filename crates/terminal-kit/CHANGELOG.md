# Changelog

## [Unreleased]

- `new_posts::websocket` bounds the connection and the TLS and WebSocket handshakes to 10 seconds each, so a stream whose server accepts and then says nothing ends instead of holding its thread.

## [0.16.0] - 2026-11-29

- Share footer hints, media viewer chrome, inline video scheduling and mouse input across the clients.
- Join the repository release version shared by all four clients.
