import { http, type HttpRequestConfig } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { McpScreen } from './contract.gen';
import type { MessageKey } from './i18n';
import { iconNode } from './icon-nodes';
import { screenPartData, onlyTableRange } from './screens';

afterEach(() => vi.restoreAllMocks());

describe('screens', () => {
    it('read a part under its own query', async () => {
        const request = vi.fn<(config: HttpRequestConfig) => Promise<unknown>>(async () => ({
            status: 200,
            headers: {},
            data: '{}',
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        await screenPartData('/admin/screens/s1/0', { page: 2, sort: '-title' });
        expect(request.mock.calls.map(([config]) => [config.method, config.url, config.params])).toEqual([
            ['get', '/admin/screens/s1/0', { page: 2, sort: '-title' }],
        ]);
    });

    it('keep the drawings that a part holds, under the kind that names its data', async () => {
        const nodes = (name: string) => ({ [name]: [['path', { d: name }]] });
        const parts = [
            { type: 'table', table: { resource: { iconNodes: nodes('scan-eye') }, recordIconNodes: nodes('pin') } },
            {
                type: 'record',
                record: {
                    resource: { iconNodes: nodes('user') },
                    lazyEntries: { fee: { iconNodes: nodes('coins') } },
                    optionLabels: { icon: nodes('mic') },
                },
            },
            { type: 'stats', stats: { iconNodes: nodes('clock') } },
            { type: 'chart', chart: { iconNodes: nodes('chart-pie') } },
            { type: 'widget', data: { iconNodes: nodes('flame') } },
        ];
        const request = vi.fn(() => Promise.resolve({ status: 200, headers: {}, data: JSON.stringify(parts.shift()) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        while (parts.length > 0) await screenPartData('/admin/screens/s1/0');
        for (const name of ['scan-eye', 'pin', 'user', 'coins', 'mic', 'clock', 'chart-pie', 'flame']) {
            expect(iconNode(name), name).toEqual(nodes(name)[name]);
        }
    });
});

it('gives the range of a table that is alone on its screen, and has no heading beside it', () => {
    const t = (key: MessageKey) => key;
    const answer = (parts: { heading?: string }[], types = ['table']) =>
        ({
            screen: { parts },
            data: Object.fromEntries(
                types.map((type, at) => [
                    at,
                    { type, table: { records: { data: [{}], from: 1, to: 1, total: 1 }, resource: { table: {} } } },
                ]),
            ),
        }) as unknown as McpScreen;
    expect(onlyTableRange(answer([{}]), t)).toBeDefined();
    expect(onlyTableRange(answer([{ heading: 'Posts' }]), t)).toBeUndefined();
    expect(onlyTableRange(answer([{}], ['stats']), t)).toBeUndefined();
    expect(onlyTableRange(answer([{}, {}], ['table', 'table']), t)).toBeUndefined();
});
