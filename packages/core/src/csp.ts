// The document's policy is the first page's, so its nonce holds for every visit. The browser hides the nonce from the
// tag's attribute, so this reads the property.
export const cspNonce: string | undefined =
    (typeof document === 'undefined'
        ? undefined
        : document.querySelector<HTMLMetaElement>('meta[property="csp-nonce"]')?.nonce) || undefined;
