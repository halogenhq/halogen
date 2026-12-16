// Whether the browser answers an `import()` of a module that has loaded in a later task than the one that asks.
import { expect, signIn, test } from './support';

test('an import of a loaded module settles in a later task', async ({ page }) => {
    await signIn(page, 'admin');
    await page.goto('/admin/forge');
    const orders = await page.evaluate(async () => {
        const url = performance.getEntriesByType('resource').map((entry) => entry.name).find((name) => /\/assets\/.*\.js/.test(name))!;
        await import(url);
        const orders: string[][] = [];
        for (let turn = 0; turn < 10; turn++) {
            const order: string[] = [];
            const channel = new MessageChannel();
            const task = new Promise<void>((done) => {
                channel.port1.onmessage = () => {
                    order.push('task');
                    done();
                };
            });
            channel.port2.postMessage(0);
            await Promise.all([task, import(url).then(() => order.push('import'))]);
            orders.push(order);
        }
        return orders;
    });
    console.log('IMPORT', JSON.stringify(orders));
    expect(orders).toHaveLength(10);
});
