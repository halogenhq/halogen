/**
 * The nonce of the panel's Content Security Policy, which a `<style>` element that a component adds needs: the
 * document's policy is the first page's, so its nonce holds for every visit. The page's
 * `<meta property="csp-nonce">` carries it, and the browser hides it from the attribute, so it reads the property.
 */
export const cspNonce: string | undefined =
    (typeof document === 'undefined'
        ? undefined
        : document.querySelector<HTMLMetaElement>('meta[property="csp-nonce"]')?.nonce) || undefined;
