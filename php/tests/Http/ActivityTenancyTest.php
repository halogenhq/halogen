<?php

declare(strict_types=1);

use Halogen\ActivityLog\ActivityLog;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Tests\DepotTestCase;
use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Tests\Fixtures\Depot\OrderResource;
use Halogen\Tests\Fixtures\Newsroom\DeskPolicy;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Illuminate\Database\Events\QueryExecuted;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Str;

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

it('reads the tenant\'s entries only', function () {
    Gate::policy(Editor::class, DeskPolicy::class);
    [$forge, $editor] = depot();
    [$anvil] = depot(slug: 'anvil');
    $editor->publications()->attach($anvil);
    $log = fn (string $event, array $of): bool => ActivityLogEntry::query()->insert(['id' => strtolower((string) Str::ulid()), 'panel' => 'depot', 'event' => $event, 'user_id' => $editor->id, 'changes' => '[]', 'created_at' => now(), ...$of]);
    $theirs = order($anvil, 'A-1');
    $log('of-a-packer', ['tenant' => $anvil->id, 'resource' => 'editors', 'record_key' => $editor->id]);
    $log('of-the-tenant', ['tenant' => $forge->id, 'resource' => 'orders', 'record_key' => order($forge, 'F-1')->id]);
    $log('of-no-tenant', ['resource' => 'orders', 'record_key' => order($forge, 'F-2')->id]);
    $log('of-no-resource', []);
    foreach (range(1, 250) as $ignored) {
        $log('theirs', ['tenant' => $anvil->id, 'resource' => 'orders', 'record_key' => $theirs->id]);
    }
    switchTo($editor);

    $reads = 0;
    DB::listen(function (QueryExecuted $query) use (&$reads): void {
        $reads += (int) (str_contains($query->sql, 'halogen_activity_log') && str_contains($query->sql, 'order by'));
    });
    // A packer works for both titles, so the entries that the other wrote about them show too.
    expect(heardIn('forge'))->toBe(['of-no-resource', 'of-no-tenant', 'of-the-tenant', 'of-a-packer'])->and($reads)->toBe(1);
});

it('offers the people who have an entry and may open the tenant, in one query', function () {
    [, $editor] = depot();
    [, $stranger] = depot(slug: 'anvil');
    depot();
    foreach ([$editor, $editor, $stranger] as $user) {
        ActivityLogEntry::query()->forceCreate(['user_id' => $user->id, 'panel' => 'depot', 'event' => 'logged_in', 'changes' => []]);
    }
    ActivityLogEntry::query()->forceCreate(['user_id' => 'gone', 'panel' => 'depot', 'event' => 'logged_in', 'changes' => []]);
    switchTo($editor);
    $reads = [];
    DB::listen(function (QueryExecuted $query) use (&$reads): void {
        $sql = str_replace(['"', '`'], '', $query->sql);
        if (str_contains($sql, 'distinct') || str_contains($sql, 'exists (select * from halogen_activity_log')) {
            $reads[] = $sql;
        }
    });

    expect(data_get(activity(panel: 'depot/forge'), 'resource.table.filters.0.options'))->toBe([$editor->id => $editor->name])
        ->and($reads)->toHaveCount(1)->and($reads[0])->not->toContain('distinct');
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
    $one->publications()->detach();
    $one->delete();
    expect($titles())->toBe([$one->id => 'Grace Hopper', $two->id => 'Alan Turing']);

    // The packer of another tenant is a key, whatever the log holds, and so is one that an entry of another tenant names.
    $entry = ActivityLogEntry::query()->orderByDesc('id')->firstOrFail();
    $entry->forceFill(['changes' => [['field' => 'packer_id', 'old' => $one->id, 'new' => $stranger->id, 'labels' => ['packer_id' => [
        ['value' => (string) $one->id, 'label' => 'Grace Hopper'], ['value' => (string) $stranger->id, 'label' => 'Edsger Dijkstra'],
    ]]]]])->save();
    expect($titles())->toBe([$one->id => 'Grace Hopper']);
    $entry->forceFill(['tenant' => 'another'])->save();
    /** @var list<array<string, mixed>> $changes */
    $changes = get("/depot/forge/orders/{$order->id}", [
        'X-Inertia' => 'true', 'X-Inertia-Version' => version('depot'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/View', 'X-Inertia-Partial-Data' => 'activity',
    ])->assertOk()->json('props.activity.data.0.changes');
    expect($changes)->toHaveCount(1)->and($changes[0]['new'])->toBe($stranger->id)->and($changes[0])->not->toHaveKey('optionLabels');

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
