// @vitest-environment jsdom
import { runNetwork } from '@halogenhq/conformance';
import { vi } from 'vitest';
import { mount } from '@/test/mount-scene';

const network = vi.hoisted(() => ({ isDown: false }));

vi.mock('@/components/actions/action-chunks', async (original) => {
    const { chunks, ...rest } = await original<typeof import('@/components/actions/action-chunks')>();
    const overNetwork = (load: () => Promise<unknown>) => () =>
        network.isDown ? Promise.reject(new Error('offline')) : load();
    return {
        ...rest,
        chunks: Object.fromEntries(Object.entries(chunks).map(([name, load]) => [name, overNetwork(load)])),
    };
});

runNetwork({ mount, network });
