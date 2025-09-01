# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial release of tauri-plugin-intent
- Android Intent support with full parameter options
- Cross-platform desktop fallback using system default handlers
- TypeScript API with type definitions
- Convenience functions for common intents (phone, URL, email, SMS)
- Support for intent extras with multiple data types
- Intent flags support (NEW_TASK, CLEAR_TOP, etc.)
- Comprehensive error handling and response types
- Leptos framework integration example
- Full documentation with usage examples

### Features
- `openIntent()` - Generic intent opener with full parameter support
- `openPhoneDialer()` - Convenience function for phone dialer
- `openUrl()` - Convenience function for opening URLs
- `sendEmail()` - Convenience function for email composition
- `sendSms()` - Convenience function for SMS messaging
- Rust API for server-side intent operations
- Permission system with auto-generated capabilities

### Supported Platforms
- Android (full intent support)
- iOS (system handler fallback)
- Windows (system handler fallback)  
- macOS (system handler fallback)
- Linux (system handler fallback)

### Examples
- Leptos integration with complete UI examples
- Phone dialer integration
- URL opening with error handling
- Email composition with pre-filled fields
- SMS messaging examples

## [0.1.0] - 2024-12-19

### Added
- Project initialization
- Basic plugin structure
- Android Kotlin implementation
- TypeScript guest API
- Permission system setup
- Build configuration
- Documentation foundation