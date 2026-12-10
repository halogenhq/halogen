/** Whether the browser takes WebAuthn's options as the server's JSON. */
export function isPasskeySupported() {
    return typeof PublicKeyCredential !== 'undefined' && 'parseRequestOptionsFromJSON' in PublicKeyCredential;
}

/** Makes a passkey with the server's options, WebAuthn's JSON under `publicKey`, and answers its credential's JSON. */
export async function createPasskey(options: { publicKey: PublicKeyCredentialCreationOptionsJSON }) {
    const credential = await navigator.credentials
        .create({ publicKey: PublicKeyCredential.parseCreationOptionsFromJSON(options.publicKey) })
        .catch(() => null);
    return credential instanceof PublicKeyCredential ? JSON.stringify(credential.toJSON()) : null;
}

/**
 * Asks for one of the user's passkeys with the server's options, WebAuthn's JSON under `publicKey`, and answers the
 * assertion's JSON, or null when the user cancels or the device refuses.
 */
export async function getPasskey(options: { publicKey: PublicKeyCredentialRequestOptionsJSON }) {
    const credential = await navigator.credentials
        .get({ publicKey: PublicKeyCredential.parseRequestOptionsFromJSON(options.publicKey) })
        .catch(() => null);
    return credential instanceof PublicKeyCredential ? JSON.stringify(credential.toJSON()) : null;
}
