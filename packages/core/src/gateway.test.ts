// @vitest-environment jsdom
import { http, HttpNetworkError, HttpResponseError } from '@inertiajs/core';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { followGateway } from './gateway';

let answer: { status: number; data: string; headers?: string };
let stop: () => void;

beforeEach(() => {
    vi.stubGlobal(
        'XMLHttpRequest',
        class {
            status = 0;
            responseText = '';
            onload = () => {};
            open() {}
            setRequestHeader() {}
            getAllResponseHeaders = () => answer.headers ?? '';
            send() {
                this.status = answer.status;
                this.responseText = answer.data;
                this.onload();
            }
        },
    );
    stop = followGateway();
});

afterEach(() => {
    stop();
    vi.unstubAllGlobals();
});

const ask = () => http.getClient().request({ method: 'get', url: '/admin/posts' });

it.each([502, 504, 520, 524])('fails a request like a lost connection when a gateway answers %i', async (status) => {
    answer = { status, data: '<html><h1>Bad Gateway</h1></html>', headers: 'Content-Type: text/html' };
    const failure = await ask().catch((error: unknown) => error);
    expect(failure).toBeInstanceOf(HttpNetworkError);
    expect((failure as HttpNetworkError).url).toBe('/admin/posts');
});

it.each([
    ["the panel's page", { status: 502, data: '{"component":"Halogen/Error"}', headers: 'X-Inertia: true' }],
    ["the application's message", { status: 502, data: '{"message":"Couldn’t find the address."}' }],
    ['another failure', { status: 500, data: '<html>' }],
])('leaves %s as the server answered it', async (_, given) => {
    answer = given;
    await expect(ask()).rejects.toBeInstanceOf(HttpResponseError);
});
