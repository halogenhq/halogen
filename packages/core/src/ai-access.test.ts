import { describe, expect, it } from 'vitest';
import { clientSite } from './ai-access';

describe('clientSite', () => {
    const at = (clientUri?: string) => clientSite({ name: 'Claude', host: 'claude.ai', clientUri });

    it("is the client's home page at the host that the user is asked to trust", () => {
        expect(at('https://claude.ai/about')).toBe('https://claude.ai/about');
        expect(at()).toBeUndefined();
        expect(at('https://anthropic.com')).toBeUndefined();
        expect(at('https://claude.ai:8443')).toBeUndefined();
        expect(at('http://claude.ai')).toBeUndefined();
        expect(at('claude.ai')).toBeUndefined();
    });
});
