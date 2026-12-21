// Whether the browser takes WebAuthn's options as the server's JSON.
export function isPasskeySupported() {
    return typeof PublicKeyCredential !== 'undefined' && 'parseRequestOptionsFromJSON' in PublicKeyCredential;
}

// The new credential's JSON, or null when the user cancels or the device refuses.
export async function createPasskey(options: { publicKey: PublicKeyCredentialCreationOptionsJSON }) {
    const credential = await navigator.credentials
        .create({ publicKey: PublicKeyCredential.parseCreationOptionsFromJSON(options.publicKey) })
        .catch(() => null);
    return credential instanceof PublicKeyCredential ? JSON.stringify(credential.toJSON()) : null;
}

// Whether the browser offers the passkeys in a field's autofill, whose `autocomplete` names `webauthn`.
export async function isConditionalMediationAvailable() {
    if (!isPasskeySupported() || !('isConditionalMediationAvailable' in PublicKeyCredential)) return false;
    return PublicKeyCredential.isConditionalMediationAvailable().catch(() => false);
}

// The assertion's JSON, or null when the user cancels, the device refuses or `signal` aborts. With `conditional`
// mediation, the browser waits for the user to pick a passkey from a field's autofill.
export async function getPasskey(
    options: { publicKey: PublicKeyCredentialRequestOptionsJSON },
    request: { mediation?: CredentialMediationRequirement; signal?: AbortSignal } = {},
) {
    const credential = await navigator.credentials
        .get({ publicKey: PublicKeyCredential.parseRequestOptionsFromJSON(options.publicKey), ...request })
        .catch(() => null);
    return credential instanceof PublicKeyCredential ? JSON.stringify(credential.toJSON()) : null;
}
