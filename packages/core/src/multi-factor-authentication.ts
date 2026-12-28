/** @module @internal */

// `@halogenhq/core/multi-factor-authentication`: the browser's half of the panel's passkeys, and the QR code that an
// authenticator app scans. Only the account's pages import it, so the panel's shell leaves it and its encoder out.
export { createPasskey, getPasskey, isConditionalMediationAvailable, isPasskeySupported } from './passkeys';
export { qrCode } from './qr-code';
