<?php

declare(strict_types=1);

use Halogen\Action\Definition;
use Halogen\Action\ExportBulkAction;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Eloquent\Columns;
use Halogen\Events\BulkActionRan;
use Halogen\Events\QueuedActionEnd;
use Halogen\Events\QueuedActionEnded;
use Halogen\Events\QueuedActionStarted;
use Halogen\Http\BulkOutcome;
use Halogen\Runs\ActionRun;
use Halogen\Runs\ChunkOutcome;
use Halogen\Runs\FinishAction;
use Halogen\Runs\RunAction;
use Halogen\Schema\SearchMode;
use Halogen\Table\Group;
use Halogen\Table\NumberConstraint;
use Halogen\Table\QueryBuilder;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\DepotTestCase;
use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Tests\Fixtures\Depot\OrderResource;
use Halogen\Tests\Fixtures\Depot\OrderStatus;
use Halogen\Tests\Fixtures\Depot\Pack;
use Halogen\Tests\Fixtures\Depot\PackTogether;
use Halogen\Tests\Fixtures\Depot\StockDashboard;
use Halogen\Tests\Fixtures\Depot\Weigh;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\MigratedTables;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Schema;

use function Pest\Laravel\assertDatabaseCount;
use function Pest\Laravel\get;
use function Pest\Laravel\travel;

uses(DepotTestCase::class);

beforeEach(fn () => config(['queue.default' => 'database']));

/** @param list<string> $keys */
function packing(array $keys, string $note = 'Mind the glass', string $action = 'pack'): void
{
    send("/depot/forge/orders/bulk-actions/{$action}", ['keys' => $keys, 'input' => ['note' => $note, 'password' => 'secret-password']])->assertRedirect('http://localhost/depot/forge/orders')->assertSessionHasNoErrors();
}

/** @return ArrayObject<int, QueuedActionStarted|QueuedActionEnded> As a plugin's listener hears them. */
function hearRuns(): ArrayObject
{
    /** @var ArrayObject<int, QueuedActionStarted|QueuedActionEnded> $heard */
    $heard = new ArrayObject;
    Event::listen(fn (QueuedActionStarted|QueuedActionEnded $event) => $heard->append($event));

    return $heard;
}

/** @param Closure(Table): Table $narrowed What the table adds. */
function ordersWith(Closure $narrowed): void
{
    $order = new Columns(Order::class);
    OrderResource::$table = fn (): Table => $narrowed(Table::make([TextColumn::make($order->reference)->searchable()->sortable()])->defaultSort($order->reference)->toolbarActions([ExportBulkAction::make(), Pack::class]));
}

/** The job that waits first, as the worker reads it. */
function waitingJob(): string
{
    return textOf(decrypt(textOf(data_get(json_decode(textOf(DB::table('jobs')->orderBy('id')->value('payload')), true), 'data.command'))));
}

function sentOrders(): int
{
    return Order::query()->where('status', OrderStatus::Sent)->count();
}

it('runs a selection in jobs of a hundred records, and says how far it is', function () {
    $ran = [];
    Event::listen(function (BulkActionRan $event) use (&$ran): void {
        $ran[] = $event->batch;
    });
    [$publication, $editor] = depot();
    $keys = orders($publication, 250);

    packing($keys);
    expect(sentOrders())->toBe(0);
    [$run] = runsOf();
    expect($run)->toMatchArray(['label' => 'Pack', 'records' => 250, 'isCancelled' => false, 'isWaiting' => true])
        ->and($run)->not->toHaveKeys(['progress', 'notification'])->and($run['cancelUrl'])->toBe('/depot/forge/queued-runs/'.textOf($run['id']));

    workOnce();
    expect(sentOrders())->toBe(100)->and(runsOf()[0]['progress'])->toBe(33);
    // One that somebody else sent meanwhile is left.
    Order::query()->whereKey($keys[150])->update(['status' => OrderStatus::Sent]);
    work();
    expect(sentOrders())->toBe(250)->and(told($editor))->toMatchArray(['status' => 'warning', 'title' => 'Pack: done for 249, skipped 1'])
        ->and($ran)->toHaveCount(249)->and(array_unique($ran))->toBe([$run['id']])
        // Every page that the user has open reads how it went, for a minute.
        ->and(runsOf()[0])->toMatchArray(['progress' => 100, 'notification' => told($editor)])->and(runsOf()[0])->not->toHaveKey('cancelUrl')->and(runsOf())->toHaveCount(1);
    Date::setTestNow(now()->addMinute());
    expect(runsOf())->toBe([]);
});

it('reads no batch of a run that ended', function () {
    [$publication] = depot();
    packing(orders($publication, 2));
    $read = function (): int {
        DB::flushQueryLog();
        expect(runsOf())->toHaveCount(1);

        return count(array_filter(DB::getQueryLog(), fn (array $ran): bool => str_contains($ran['query'], 'job_batches')));
    };
    DB::enableQueryLog();
    expect($read())->toBe(1);
    work();
    expect($read())->toBe(0);
});

it('keeps what the user typed out of plain sight, and the password out of it altogether', function () {
    [$publication] = depot();
    packing(orders($publication, 1), 'Top secret note');
    $kept = json_encode([DB::table('jobs')->get(), DB::table('job_batches')->get()], JSON_THROW_ON_ERROR);
    expect($kept)->not->toContain('Top secret note')->and($kept)->not->toContain('secret-password');
    expect(waitingJob())->toContain('Top secret note')->and(waitingJob())->not->toContain('secret-password');
    send('/depot/forge/orders/bulk-actions/pack', ['keys' => ['1'], 'input' => ['note' => 'x', 'password' => 'wrong']])->assertSessionHasErrors('password');
    assertDatabaseCount('job_batches', 1);
});

it('stops the records that wait, for the user who started the run alone', function () {
    [$publication, $editor] = depot();
    $mill = publication('mill');
    $editor->publications()->attach($mill);
    packing(orders($publication, 250));
    workOnce();
    $url = runsOf()[0]['cancelUrl'];
    assert(is_string($url));

    expect(runsOf('/depot/mill/orders'))->toBe([]);
    send(str_replace('forge', 'mill', $url), [], 'delete')->assertNotFound();
    $other = Editor::query()->create(['name' => 'Eve', 'email' => 'eve@example.com', 'password' => 'secret-password', 'role' => 'admin']);
    $other->publications()->attach($publication);
    switchTo($other);
    expect(runsOf())->toBe([]);
    send($url, [], 'delete')->assertNotFound();
    switchTo($editor);
    send($url, [], 'delete')->assertRedirect('http://localhost/depot/forge/orders');
    expect(runsOf()[0])->toMatchArray(['isCancelled' => true])->and(runsOf()[0])->not->toHaveKeys(['cancelUrl', 'notification']);

    work();
    expect(sentOrders())->toBe(100)->and(told($editor))->toMatchArray(['title' => 'Pack: done for 100, skipped 150', 'body' => '150 not attempted: the run was cancelled.'])
        ->and(runsOf()[0]['notification'] ?? null)->toBe(told($editor));
});

it('asks again for the user, the panel, the tenant and each record', function (Closure $change, ?string $title) {
    [$publication, $editor] = depot();
    packing(orders($publication, 150));
    workOnce();
    $change($editor);
    work();
    expect(sentOrders())->toBe(100)->and($title === null ? $editor->notifications()->count() : told($editor)['title'])->toBe($title ?? 0);
})->with([
    'the user' => [function (Editor $editor) {
        $editor->publications()->detach();
        $editor->delete();
    }, null],
    'the panel' => [fn (Editor $editor) => $editor->forceFill(['role' => 'reader'])->save(), 'Pack: done for 100, skipped 50'],
    'the tenant' => [fn (Editor $editor) => $editor->publications()->detach(), 'Pack: done for 100, skipped 50'],
    'the list' => [fn (Editor $editor) => $editor->forceFill(['role' => 'guest'])->save(), 'Pack: done for 100, skipped 50'],
    'the tenant of a record' => [fn (Editor $editor) => Order::query()->where('status', '!=', OrderStatus::Sent)->update(['publication_id' => publication('mill')->id]), 'Pack: done for 100, skipped 50'],
]);

it('says which records failed, and no secret of why', function () {
    [$publication, $editor] = depot();
    packing(orders($publication, 4), 'break');
    work();
    expect(told($editor))->toMatchArray(['status' => 'warning', 'title' => 'Pack: done for 2, skipped 2', 'body' => 'F-2 failed: The box is broken. F-3 failed.'])->and(sentOrders())->toBe(2);
});

it('writes no record twice', function () {
    [$publication, $editor] = depot();
    packing(orders($publication, 150));
    $copy = DB::table('jobs')->get()->map(fn (stdClass $job): array => array_diff_key((array) $job, ['id' => 0]))->all();
    workOnce();
    // A queue that hands out the first job again, and an operator who tries the jobs of a run that is over.
    DB::table('jobs')->insert($copy[0]);
    work();
    expect(told($editor)['title'])->toBe('Pack: done for 150')->and(sentOrders())->toBe(150);
    // The log keeps each record once, for the user who started the run.
    $entries = ActivityLogEntry::query()->where('event', 'pack')->get();
    expect($entries->pluck('record_key')->unique())->toHaveCount(150)->and($entries)->toHaveCount(150)
        ->and($entries->pluck('user_id')->unique()->all())->toBe([(string) $editor->id])->and($entries->pluck('batch')->unique())->toHaveCount(1);
    Order::query()->update(['status' => OrderStatus::Open]);
    DB::table('jobs')->insert($copy);
    work();
    expect(sentOrders())->toBe(0)->and($editor->notifications()->count())->toBe(1);
});

it('says of a worker that died where it stopped', function () {
    [$publication, $editor] = depot();
    packing(orders($publication, 120));
    $job = unserialize(waitingJob());
    assert($job instanceof RunAction);
    $run = (new ReflectionProperty($job, 'run'))->getValue($job);
    assert($run instanceof ActionRun);
    // What the first job left as the worker was killed at its second record. The queue hands the job out once more.
    $kept = ChunkOutcome::of($run, 0);
    $outcome = new BulkOutcome('Pack');
    $outcome->succeed('1', 'F-1');
    $kept->start(false);
    $kept->advance($outcome, '2');
    work();
    expect(told($editor))->toMatchArray(['title' => 'Pack: done for 21, skipped 99', 'body' => '1 failed: out of time. 98 not attempted: out of time.'])->and(sentOrders())->toBe(20);
});

it('tells its user once, though the last job dies, fails and is handed out twice', function () {
    [$publication, $editor] = depot();
    packing(orders($publication, 4));
    workOnce();
    $copy = array_diff_key((array) DB::table('jobs')->sole(), ['id' => 0]);
    diesAtWork(FinishAction::class);
    failsToTell();
    foreach ([90, 30] as $seconds) {
        travel($seconds)->seconds();
        expect($editor->notifications()->count())->toBe(0);
        work();
    }
    DB::table('jobs')->insert($copy);
    work();
    expect(told($editor)['title'])->toBe('Pack: done for 4')->and(DB::table('jobs')->count())->toBe(0);
});

it('waits for a worker of its queue until its first job begins', function () {
    [$publication] = depot();
    $keys = orders($publication, 150);
    packing($keys, 'Ribbon', 'pack-together');
    config(['app.debug' => false]);
    expect(runsOf()[0])->toHaveKey('isWaiting', true)->and(runsOf()[0])->not->toHaveKey('progress')->and(runsOf()[0])->not->toHaveKey('workerCommand');
    config(['app.debug' => true]);
    expect(runsOf()[0]['workerCommand'] ?? null)->toBe('php artisan queue:work --queue=packing');
    packing($keys);
    expect(runsOf()[1])->toMatchArray(['isWaiting' => true, 'workerCommand' => 'php artisan queue:work']);
    workOnce();
    expect(runsOf()[1])->toMatchArray(['isWaiting' => false, 'progress' => 50])->and(runsOf()[1])->not->toHaveKey('workerCommand');
});

it('runs a whole selection in one job, and one that says how it went itself', function () {
    [$publication, $editor] = depot();
    packing(orders($publication, 120), 'Ribbon', 'pack-together');
    expect(DB::table('jobs')->pluck('queue')->all())->toBe(['packing']);
    Artisan::call('queue:work', ['--stop-when-empty' => true, '--sleep' => 0, '--memory' => 4096, '--queue' => 'packing,default']);
    expect(told($editor))->toMatchArray(['status' => 'success', 'title' => '120 in one box: Ribbon.'])->and(sentOrders())->toBe(120);
});

it('runs an action of one record', function (string $note, array $told, bool $isWritten) {
    [$publication, $editor] = depot();
    $order = order($publication, 'F-1');
    send("/depot/forge/orders/{$order->id}/actions/weigh", ['note' => $note]);
    expect(runsOf()[0])->toMatchArray(['label' => 'Weigh', 'records' => 1])->and(runsOf()[0])->not->toHaveKey('progress')->and($order->refresh()->note)->toBeNull();
    work();
    expect(told($editor))->toMatchArray($told)->and($order->refresh()->note)->toBe($isWritten ? $note : null)->and(runsOf()[0]['notification'] ?? null)->toBe(told($editor));
})->with([
    ['Light', ['status' => 'success', 'title' => 'Weighed F-1.'], true],
    ['quiet', ['status' => 'success', 'title' => 'Weigh finished'], true],
    ['fail', ['status' => 'danger', 'title' => 'The scale is off.'], false],
    ['break', ['status' => 'danger', 'title' => 'Weigh didn\'t finish'], false],
]);

it('keeps what an action wrote before it failed, where it runs outside a transaction', function () {
    $order = new Columns(Order::class);
    $outside = fn (Definition $action): Definition => $action->withoutDatabaseTransactions();
    OrderResource::$table = fn (): Table => Table::make([TextColumn::make($order->reference)])->toolbarActions([Pack::using($outside)])->recordActions([Weigh::using($outside)]);
    [$publication, $editor] = depot();
    $keys = orders($publication, 4);
    packing($keys, 'break');
    work();
    expect(told($editor))->toMatchArray(['title' => 'Pack: done for 2, skipped 2', 'body' => 'F-2 failed: The box is broken. F-3 failed.'])->and(sentOrders())->toBe(4);

    $open = order($publication, 'F-5');
    send("/depot/forge/orders/{$open->id}/actions/weigh", ['note' => 'fail']);
    work();
    expect($open->refresh()->note)->toBe('fail');
});

it('refuses a record that changed, went away or left the user meanwhile', function (Closure $change, string $title) {
    [$publication, $editor] = depot();
    $order = order($publication, 'F-1');
    $version = data_get(wire(propsOf(get('/depot/forge/orders'), 'ResourcesIndexProps')), "recordActions.{$order->id}.weigh.version");
    assert(is_string($version));
    send("/depot/forge/orders/{$order->id}/actions/weigh", ['note' => 'Light'], version: $version);
    $change($order, $editor);
    work();
    expect(told($editor))->toMatchArray(['status' => 'danger', 'title' => $title])->and(Order::query()->where('note', 'Light')->count())->toBe(0);
})->with([
    [fn (Order $order) => $order->forceFill(['total' => 9, 'updated_at' => now()->addMinute()])->save(), 'The order has changed. Reload and try again.'],
    [fn (Order $order) => $order->delete(), 'The record no longer exists, so nothing was saved'],
    [fn (Order $order) => $order->forceFill(['status' => OrderStatus::Sent])->save(), 'It left the depot.'],
    [fn (Order $order, Editor $editor) => $editor->forceFill(['role' => 'reader'])->save(), 'Weigh didn\'t finish'],
]);

it('runs one at a time where the action says so', function () {
    [$publication, $editor] = depot();
    $editor->publications()->attach($mill = publication('mill'));
    [$ours, $theirs] = [order($publication, 'F-1'), order($mill, 'M-1')];
    send('/depot/forge/orders/actions/count-stock', ['note' => 'one']);
    expect(runsOf()[0])->toMatchArray(['label' => 'Count stock', 'records' => 0]);
    send('/depot/forge/orders/actions/count-stock', ['note' => 'two']);
    expect(toasted())->toBe(['status' => 'warning', 'title' => 'Count stock is running already']);
    // The other tenant's runs beside it.
    send('/depot/mill/orders/actions/count-stock', ['note' => 'three']);
    expect(runsOf('/depot/mill/orders'))->toHaveCount(1);
    assertDatabaseCount('job_batches', 2);
    work();
    send('/depot/forge/orders/actions/count-stock', ['note' => 'four']);
    expect(runsOf())->toHaveCount(2);
});

it('runs an action of a page while its user may open it', function (string $role, array $told) {
    [$publication, $editor] = depot();
    order($publication, 'F-1');
    send('/depot/forge/stock/actions/recount', [])->assertStatus(302);
    $editor->forceFill(['role' => $role])->save();
    work();
    expect(told($editor))->toMatchArray($told);
})->with([
    ['admin', ['status' => 'success', 'title' => '1 on the shelf.']],
    ['editor', ['status' => 'danger', 'title' => 'Recount didn\'t finish']],
]);

it('runs in the request on a connection that has no worker', function () {
    config(['queue.default' => 'sync']);
    [$publication, $editor] = depot();
    $order = order($publication, 'F-1');
    packing([(string) $order->id]);
    expect(told($editor)['title'])->toBe('Pack: done for 1')->and($order->refresh()->status)->toBe(OrderStatus::Sent);
    $editor->notifications()->delete();
    $order->forceFill(['status' => OrderStatus::Open])->save();
    send("/depot/forge/orders/{$order->id}/actions/weigh", ['note' => 'break'])->assertRedirect();
    expect(told($editor)['title'])->toBe('Weigh didn\'t finish');
});

it('finds a resource and a page that the container builds of another class', function () {
    app()->bind(OrderResource::class, fn (): OrderResource => new class extends OrderResource {});
    app()->bind(StockDashboard::class, fn (): StockDashboard => new class extends StockDashboard
    {
        public function slug(): string
        {
            return 'stock';
        }
    });
    [$publication, $editor] = depot();
    packing(orders($publication, 1));
    work();
    expect(told($editor)['title'])->toBe('Pack: done for 1')->and(sentOrders())->toBe(1);
    $editor->notifications()->delete();
    send('/depot/forge/stock/actions/recount', [])->assertStatus(302);
    work();
    expect(told($editor)['title'])->toBe('1 on the shelf.');
});

it('tells a listener when a run starts and how it ended', function (string $note, Closure $meanwhile, QueuedActionEnd $end, int $succeeded) {
    [$publication, $editor] = depot();
    $heard = hearRuns();
    packing(orders($publication, 150), $note);
    expect($heard)->toHaveCount(0);
    $run = [
        'run' => textOf(runsOf()[0]['id']), 'panel' => 'depot', 'tenant' => $publication->id, 'resource' => OrderResource::class, 'page' => null,
        'action' => 'pack', 'label' => 'Pack', 'actor' => $editor->id, 'records' => 150,
    ];
    workOnce();
    expect($heard)->toHaveCount(1)->and($heard[0])->toEqual(new QueuedActionStarted(...$run));
    $meanwhile();
    work();
    expect($heard)->toHaveCount(2)->and($heard[1])->toEqual(new QueuedActionEnded(...$run, succeeded: $succeeded, end: $end));
})->with([
    'finished' => ['Mind the glass', fn () => null, QueuedActionEnd::Finished, 150],
    'finished, but for some' => ['break', fn () => null, QueuedActionEnd::Finished, 148],
    'cancelled' => ['Mind the glass', fn () => send(textOf(runsOf()[0]['cancelUrl']), [], 'delete'), QueuedActionEnd::Cancelled, 100],
]);

it('tells a listener the end alone of a run that the panel let nobody start', function () {
    [$publication, $editor] = depot();
    $heard = hearRuns();
    packing(orders($publication, 2));
    $editor->forceFill(['role' => 'reader'])->save();
    work();
    expect($heard)->toHaveCount(1)->and($heard[0])->toBeInstanceOf(QueuedActionEnded::class)->toMatchObject(['end' => QueuedActionEnd::Failed, 'records' => 2, 'succeeded' => 0]);
});

it('tells a listener of a page\'s run', function () {
    depot();
    $heard = hearRuns();
    send('/depot/forge/stock/actions/recount', [])->assertStatus(302);
    work();
    expect($heard)->toHaveCount(2)
        ->and($heard[0])->toMatchObject(['resource' => null, 'page' => StockDashboard::class, 'action' => 'recount', 'records' => 0])
        ->and($heard[1])->toMatchObject(['page' => StockDashboard::class, 'end' => QueuedActionEnd::Finished]);
});

it('tells the test kit what it queued', function () {
    Bus::fake();
    [$publication] = depot();
    packing(orders($publication, 150));
    DepotTestCase::assertActionQueued(OrderResource::class, Pack::class, 2);
    expect(fn () => DepotTestCase::assertActionQueued(OrderResource::class, PackTogether::class))->toThrow('batch');
});

it('reads the records that the list shows, as an export does', function (Closure $narrowed, string $query) {
    if ($query === 'search=bee' && in_array(DB::getDriverName(), ['mysql', 'mariadb'], true)) {
        MigratedTables::$paths = [];
        Schema::table('orders', fn (Blueprint $table) => $table->fullText('reference'));
    }
    ordersWith($narrowed);
    [$publication] = depot();
    foreach (['Ant', 'Bee', 'Cat', 'Bat'] as $at => $reference) {
        order($publication, $reference, ['total' => $at + 1, 'note' => $at === 3 ? 'late' : 'early']);
    }
    order(publication('courier'), 'Bug', ['total' => 4]);
    /** @var list<string> $listed */
    $listed = data_get(wire(propsOf(get("/depot/forge/orders?{$query}"), 'ResourcesIndexProps')), 'records.data.*.reference');
    expect($listed)->not->toBe([])->and(count($listed))->toBeLessThan(4);

    $rows = streamed(export(['query' => $query, 'format' => 'csv', 'columns' => ['reference']]));
    expect(array_column(array_slice($rows, 1), 0))->toBe($listed);

    send("/depot/forge/orders/bulk-actions/pack?{$query}", ['all' => true, 'input' => ['note' => 'x', 'password' => 'secret-password']])->assertSessionHasNoErrors();
    work();
    expect(Order::query()->where('status', OrderStatus::Sent)->pluck('reference')->all())->toEqualCanonicalizing($listed);
})->with(function (): array {
    $order = new Columns(Order::class);

    return [
        'the rules of a builder' => [fn (Table $table): Table => $table->filters([QueryBuilder::make()->constraints([NumberConstraint::make($order->total)])]), http_build_query(['filter' => ['builder' => [['constraint' => 'total', 'operator' => 'is_min', 'value' => '3']]]])],
        'a group' => [fn (Table $table): Table => $table->groups([Group::make($order->note)]), 'group=-note&search=b&sort=-reference'],
        "an engine's keys" => [fn (Table $table): Table => $table->searchEngine(fn (): array => Order::query()->whereIn('reference', ['Bee', 'Cat', 'Bug'])->get()->map(fn (Order $order): int => $order->id)->all()), 'search=anything'],
        'the full text' => [fn (Table $table): Table => $table->searchMode(SearchMode::FullText), 'search=bee'],
    ];
});
