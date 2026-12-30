/** @module @internal */

// `@halogenhq/core/multi-factor-authentication`: the browser's half of the panel's passkeys, and the QR code that an
// authenticator app scans. Only the account's pages import it, so the panel's shell leaves it and its encoder out.
import type { MultiFactorAuthenticationState } from './contract.gen';

export { createPasskey, getPasskey, isConditionalMediationAvailable, isPasskeySupported } from './passkeys';
export { qrCode } from './qr-code';

// Whether the panel waits for the user to turn one on.
export function needsFactor({ isRequired, app, email, passkeys, providers }: MultiFactorAuthenticationState): boolean {
    const isOn = !!passkeys?.length || [app, email, ...(providers ?? [])].some((factor) => factor?.isEnabled);
    return isRequired && !isOn;
}
