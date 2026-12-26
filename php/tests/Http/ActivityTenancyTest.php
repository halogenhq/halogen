<?php

declare(strict_types=1);

use Halogen\ActivityLog\ActivityLog;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Tests\DepotTestCase;
use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Tests\Fixtures\Depot\OrderResource;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Illuminate\Support\Facades\Gate;

use function Pest\Laravel\get;

uses(DepotTestCase::class);

/** @return list<string> The events that the title's Activity page lists, the newest first. */
function heardIn(string $title): array
{
    /** @var list<string> */
    return data_get(activity(['filter' => ['logins' => '']], "depot/{$title}"), 'records.data.*.event');
}

it('keeps a tenant\'s entries, and those of its users alone, in its Activity page', function () {
    [$forge, $editor] = depot();
    [$anvil, $stranger] = depot(slug: 'anvil');
    switchTo($editor);
    $order = order($forge, 'F-1');
    send("/depot/forge/orders/{$order->id}", ['reference' => 'F-2', 'email' => 'f-2@example.com'], 'patch');
    ActivityLogEntry::query()->forceCreate(['user_id' => $stranger->id, 'panel' => 'depot', 'event' => 'logged_in', 'changes' => [['field' => 'ip', 'old' => null, 'new' => '192.0.2.7']]]);
    ActivityLogEntry::query()->forceCreate(['user_id' => $editor->id, 'panel' => 'depot', 'event' => 'logged_in', 'changes' => []]);
    app(ActivityLog::class)->record('counted', OrderResource::class, order($anvil, 'A-1'), $stranger->id, $anvil, 'depot');

    expect(heardIn('forge'))->toBe(['logged_in', 'updated'])
        ->and(array_keys((array) data_get(activity(panel: 'depot/forge'), 'resource.table.filters.0.options')))->toBe([$editor->id])
        ->and(activity(panel: 'depot/forge')['recordUrls'])->toContain("/depot/forge/orders/{$order->id}");

    // A record that is gone is the tenant's that the write ran under.
    Order::query()->delete();
    expect(heardIn('forge'))->toBe(['logged_in', 'updated']);
    switchTo($stranger);
    expect(heardIn('anvil'))->toBe(['counted', 'logged_in']);
    get('/depot/forge/activity')->assertNotFound();
});

it('logs an export and an import with what they took', function () {
    [$forge, $editor] = depot();
    import("Reference,Email\nF-1,a@example.com\nF-2,nobody")->assertSessionHasNoErrors();
    work();

    $entries = array_values(ActivityLogEntry::query()->orderBy('id')->get()->all());
    expect(array_map(fn (ActivityLogEntry $entry): array => [$entry->event, $entry->tenant, $entry->user_id], $entries))->toBe(array_map(
        fn (string $event): array => [$event, (string) $forge->id, (string) $editor->id],
        ['import_started', 'created', 'import_finished'],
    ))->and($entries[2]->changes)->toEqual([['field' => 'written', 'old' => null, 'new' => 1], ['field' => 'refused', 'old' => null, 'new' => 1]]);
    expect(data_get(activity(panel: 'depot/forge'), 'records.data.0.entry.changes.0.label'))->toBe('Rows written');
});

it('names a deleted record in the history of its own tenant alone', function () {
    [$forge, $editor] = depot();
    $order = order($forge, 'F-1');
    [$one, $two, $stranger] = [editor($forge), editor($forge), editor(publication('anvil'))];
    $one->forceFill(['name' => 'Grace Hopper'])->save();
    $two->forceFill(['name' => 'Alan Turing'])->save();
    $stranger->forceFill(['name' => 'Edsger Dijkstra'])->save();
    $choose = fn (Editor $packer) => send("/depot/forge/orders/{$order->id}", ['reference' => 'F-1', 'email' => 'f-1@example.com', 'packer_id' => (string) $packer->id], 'patch')->assertSessionHasNoErrors();
    $choose($one);
    $choose($two);
    $titles = fn (): array => collect((array) data_get(activity(panel: 'depot/forge'), 'records.data.0.entry.changes.0.optionLabels'))->flatten(1)->pluck('label', 'value')->all();
    expect($titles())->toBe([$one->id => 'Grace Hopper', $two->id => 'Alan Turing']);

    // A deleted packer keeps the title that the log holds.
    $one->delete();
    expect($titles())->toBe([$one->id => 'Grace Hopper', $two->id => 'Alan Turing']);

    // The packer of another tenant is a key, whatever the log holds, and so is one that an entry of another tenant names.
    $entry = ActivityLogEntry::query()->orderByDesc('id')->firstOrFail();
    $entry->forceFill(['changes' => [['field' => 'packer_id', 'old' => $one->id, 'new' => $stranger->id, 'labels' => ['packer_id' => [
        ['value' => (string) $one->id, 'label' => 'Grace Hopper'], ['value' => (string) $stranger->id, 'label' => 'Edsger Dijkstra'],
    ]]]]])->save();
    expect($titles())->toBe([$one->id => 'Grace Hopper']);
    $entry->forceFill(['tenant' => 'another'])->save();
    expect($titles())->toBe([]);

    $entry->forceFill(['tenant' => (string) $forge->id])->save();
    Gate::policy(Editor::class, new class
    {
        public function viewAny(): bool
        {
            return false;
        }
    }::class);
    expect($titles())->toBe([]);
});
