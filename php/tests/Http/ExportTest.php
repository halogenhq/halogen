<?php

declare(strict_types=1);

use Halogen\Action\ExportBulkAction;
use Halogen\Eloquent\Columns;
use Halogen\Events\ExportDownloaded;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;
use Halogen\Export\FinishExport;
use Halogen\Export\PlanExport;
use Halogen\Export\WriteExportPart;
use Halogen\Form\Field;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\Panel;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\DepotTestCase;
use Halogen\Tests\Fixtures\Depot\DepotIssue;
use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Tests\Fixtures\Depot\OrderResource;
use Halogen\Tests\Fixtures\Depot\OrderStatus;
use Halogen\Tests\Fixtures\Depot\PackerResource;
use Halogen\Tests\Fixtures\Festival\Speaker;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Events\QueryExecuted;
use Illuminate\Filesystem\FilesystemAdapter;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\LazyCollection;
use Mockery\MockInterface;

use function Pest\Laravel\artisan;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\postJson;
use function Pest\Laravel\travel;

uses(DepotTestCase::class);

it('offers the columns that the user sees, and those of its own', function () {
    [$publication] = depot('editor');
    order($publication, 'F-1');
    $schema = wire(propsOf(get('/depot/forge/orders'), 'ResourcesIndexProps'));
    $exporter = data_get($schema, 'resource.table.exporter');

    expect(data_get($exporter, 'columns'))->toBe([
        ['label' => 'Reference', 'name' => 'reference', 'selected' => true],
        ['label' => 'Email', 'name' => 'email', 'selected' => true],
        ['label' => 'Status', 'name' => 'status', 'selected' => true],
        ['label' => 'Total (EUR)', 'name' => 'total', 'selected' => true],
        ['label' => 'Weight', 'name' => 'weight', 'selected' => true],
        ['label' => 'Packer', 'name' => 'packer__name', 'selected' => true],
        ['label' => 'Sent on', 'name' => 'sent_on', 'selected' => true],
        ['label' => 'Paid at', 'name' => 'paid_at', 'selected' => true],
        ['label' => 'Note', 'name' => 'note'],
        ['label' => 'Labels', 'name' => 'tags', 'selected' => true],
        ['label' => 'Is gift', 'name' => 'is_gift', 'selected' => true],
        ['label' => 'Formula', 'name' => 'formula', 'selected' => true],
    ])
        ->and(data_get($exporter, 'formats'))->toBe(['csv', 'xlsx'])
        ->and(data_get($exporter, 'options.0.name'))->toBe('mask')
        // The toolbar has the export.
        ->and(array_column((array) data_get($schema, 'headerActions'), 'label'))->toBe(['Count stock', 'Import'])
        ->and(data_get($schema, 'resource.table.toolbarActions.0.name'))->toBe('export');

    depot('freelancer');
    $schema = wire(propsOf(get('/depot/forge/orders'), 'ResourcesIndexProps'));
    expect(data_get($schema, 'resource.table.exporter'))->toBeNull()->and(array_column((array) data_get($schema, 'headerActions'), 'name'))->not->toContain('export');
});

it('labels the choices that the options of the dialogs start with', function () {
    app()->bind(OrderResource::class, fn (): OrderResource => new class extends OrderResource
    {
        public function export(Columns $order): Exporter
        {
            return Exporter::make([ExportColumn::make($order->email)])->options(Speaker::class, $this->startsOnSteel(...));
        }

        public function import(Columns $order): Importer
        {
            return Importer::make([ImportColumn::make($order->reference)->requiredMapping()])->options(Speaker::class, $this->startsOnSteel(...));
        }

        /**
         * @param  Columns<Speaker>  $options
         * @return list<Field>
         */
        private function startsOnSteel(Columns $options): array
        {
            return [
                TextInput::make($options->name)->required(),
                Select::make($options->topic)->searchResultsUsing(fn (string $search): array => ['steel' => 'Steel'])
                    ->optionLabelsUsing(fn (array $topics): array => ['steel' => 'Steel'])->default('steel'),
            ];
        }
    });
    depot('editor');
    $schema = wire(propsOf(get('/depot/forge/orders'), 'ResourcesIndexProps'));

    expect(data_get($schema, 'resource.table.exporter.optionLabels'))->toBe(['topic' => 'Steel'])
        ->and(data_get($schema, 'resource.table.importer.optionLabels'))->toBe(['topic' => 'Steel']);
});

it('lists and exports an amount in the currency of its record', function () {
    $order = new Columns(Order::class);
    OrderResource::$table = fn (): Table => Table::make([
        TextColumn::make($order->reference),
        TextColumn::make($order->total)->money('EUR')->moneyUsing(fn (Order $order): ?string => $order->note),
    ])->toolbarActions([ExportBulkAction::make()]);
    [$publication] = depot();
    order($publication, 'F-1', ['total' => 500, 'note' => 'jpy']);
    order($publication, 'F-2', ['total' => 20]);

    $rows = (array) data_get(wire(propsOf(get('/depot/forge/orders'), 'ResourcesIndexProps')), 'records.data');
    expect(array_map(fn (mixed $row): mixed => data_get($row, '$cells.total.currency'), array_column($rows, null, 'reference')))->toEqual(['F-1' => 'JPY', 'F-2' => null])
        ->and(streamed(export(['columns' => ['reference', 'total'], 'query' => 'sort=reference'])))->toBe([['Reference', 'Total (EUR)'], ['F-1', '500 JPY'], ['F-2', '20']]);
});

it('exports an amount in minor units by those of its currency', function () {
    $order = new Columns(Order::class);
    OrderResource::$table = fn (): Table => Table::make([
        TextColumn::make($order->reference),
        TextColumn::make($order->total)->moneyUsing(fn (Order $order): ?string => $order->note)->minorUnits(),
    ])->toolbarActions([ExportBulkAction::make()]);
    [$publication] = depot();
    foreach (['JPY', 'KWD', 'USD', null] as $at => $currency) {
        order($publication, "F-{$at}", ['total' => 500, 'note' => $currency]);
    }

    expect(array_column(streamed(export(['columns' => ['reference', 'total'], 'query' => 'sort=reference'])), 1))
        ->toBe(['Total', '500 JPY', '0.500 KWD', '5.00 USD', '500']);
});

it('streams what the list shows, for a spreadsheet to read', function () {
    Event::fake([ExportDownloaded::class]);
    [$publication, $editor] = depot();
    order($publication, 'F-2', ['status' => OrderStatus::Sent, 'total' => 123450, 'weight' => 2, 'packer_id' => $editor->id, 'sent_on' => '2026-12-01', 'paid_at' => '2026-12-02 03:04:05', 'tags' => ['a', 'b'], 'is_gift' => true, 'cost' => 7]);
    order($publication, 'F-1', ['email' => '=HYPERLINK("x")@example.com']);
    order(publication('mill'), 'M-1');

    $rows = streamed(export(['query' => 'sort=-reference']));

    expect($rows)->toBe([
        ['Reference', 'Email', 'Status', 'Total (EUR)', 'Weight', 'Cost', 'Packer', 'Sent on', 'Paid at', 'Labels', 'Is gift', 'Formula'],
        ['F-2', 'f-2@example.com', 'On its way', '123450', '2.0 kg', '7', 'Ada Lovelace', '2026-12-01', '2026-12-02T03:04:05Z', '#a | #b', 'true', '=1+1'],
        ['F-1', '\'=HYPERLINK("x")@example.com', 'To pack', '0', '', '', '', '', '', '', 'false', '=1+2'],
    ]);
    Event::assertDispatched(fn (ExportDownloaded $event): bool => $event->panel === 'depot' && $event->resource === OrderResource::class && $event->actor === $editor->id);
});

it('leaves the time limit of its process as it was', function () {
    [$publication] = depot();
    order($publication, 'F-1');
    $before = (int) ini_get('max_execution_time');
    try {
        set_time_limit(1234);
        streamed(export());

        expect((int) ini_get('max_execution_time'))->toBe(1234);
    } finally {
        set_time_limit($before);
    }
});

it('takes the columns, the search, the filters and the ticked records', function () {
    [$publication] = depot();
    $orders = array_map(fn (string $reference): Order => order($publication, $reference, ['status' => $reference === 'F-3' ? OrderStatus::Sent : OrderStatus::Open]), ['F-1', 'F-2', 'F-3', 'G-1']);
    $foreign = order(publication('mill'), 'M-1');
    $columns = ['columns' => ['reference']];

    expect(array_merge(...streamed(export([...$columns, 'query' => '?search=F-&filter[status]=open']))))->toBe(['Reference', 'F-1', 'F-2'])
        ->and(array_merge(...streamed(export([...$columns, 'keys' => [(string) $orders[3]->id, (string) $foreign->id, 'nope']]))))->toBe(['Reference', 'G-1'])
        ->and(array_merge(...streamed(export([...$columns, 'except' => [(string) $orders[0]->id]]))))->toBe(['Reference', 'F-2', 'F-3', 'G-1'])
        ->and(streamed(export(['columns' => ['email', 'reference'], 'keys' => [(string) $orders[0]->id], 'options' => ['mask' => true]])))->toBe([['Reference', 'Email'], ['F-1', 'f**************']]);
});

it('refuses columns, formats and options that it does not offer', function (array $asked, string $field) {
    depot('editor');
    export($asked)->assertRedirect('http://localhost/depot/forge/orders')->assertSessionHasErrors($field);
})->with([
    'an unknown column' => [['columns' => ['password']], 'columns'],
    'one that the policy keeps' => [['columns' => ['cost']], 'columns'],
    'no column' => [['columns' => []], 'columns'],
    'an unknown format' => [['format' => 'pdf'], 'format'],
    'an option' => [['options' => ['mask' => 'sometimes']], 'options.mask'],
    'too many ticks' => [['keys' => array_map(strval(...), range(1, 1001))], 'keys'],
]);

it('writes no more than the page showed where the list reads only a part of its query', function () {
    [$publication] = depot();
    order($publication, 'F-1');
    export(['query' => 'filter[gone]=1'])->assertRedirect();
    expect(toasted()['status'] ?? null)->toBe('danger');
});

it('asks the policy, the session and the signature for a file', function () {
    [$publication, $editor] = depot();
    order($publication, 'F-1');
    $url = (string) export()->headers->get('X-Inertia-Location');
    get(str_replace('signature=', 'signature=0', $url))->assertForbidden();
    get(strtok($url, '?') ?: '')->assertForbidden();

    depot();
    get($url)->assertNotFound();
    switchTo($editor);
    $editor->forceFill(['role' => 'freelancer'])->save();
    get($url)->assertForbidden();
    $editor->forceFill(['role' => 'admin'])->save();
    get($url)->assertOk();
    get($url)->assertNotFound();

    $url = (string) export()->headers->get('X-Inertia-Location');
    Date::setTestNow(now()->addMinutes(6));
    get($url)->assertForbidden();

    depot('freelancer');
    export()->assertForbidden();
    postJson('/depot/forge/orders/actions/export')->assertNotFound();
});

it('counts the exports of each user', function () {
    [$publication] = depot();
    order($publication, 'F-1');
    foreach (range(1, 10) as $time) {
        export()->assertStatus(409);
    }
    postJson('/depot/forge/orders/exports')->assertTooManyRequests()->assertHeader('Retry-After');
    depot();
    export()->assertStatus(409);
});

it('writes a workbook from the queue, and tells its user', function () {
    [$publication, $editor] = depot();
    order($publication, 'F-1', ['total' => 1250, 'email' => '=1+1@example.com', 'weight' => '3.5', 'note' => str_repeat('a', 255)]);
    export(['format' => 'xlsx', 'columns' => ['reference', 'email', 'total', 'weight', 'formula']])->assertRedirect('http://localhost/depot/forge/orders');
    $message = told($editor);
    expect(runsOf()[0])->toMatchArray(['label' => 'Export Orders', 'records' => 0, 'isCancelled' => false, 'notification' => $message]);
    $url = fileOf($editor);
    expect($message)->toMatchArray(['title' => 'Export ready', 'body' => '1 row exported', 'status' => 'success'])->and($url)->toMatch('~^/depot/forge/orders/exports/[0-9A-Za-z]{26}\.xlsx$~');
    $answer = get($url)->assertOk()->assertHeader('Content-Type', 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet')->assertDownload('orders.xlsx');

    $path = (string) tempnam(sys_get_temp_dir(), 'xlsx');
    file_put_contents($path, $answer->streamedContent());
    $archive = new ZipArchive;
    $archive->open($path);
    $sheet = (string) $archive->getFromName('xl/worksheets/sheet1.xml');
    expect($sheet)->not->toContain('<f>')->toContain('ySplit="1"')->toContain('<v>1250</v>')
        ->and(implode($sheet, [(string) $archive->getFromName('xl/sharedStrings.xml')]))->not->toContain("'=1+1");

    // Its parts are gone, and its name says nothing to another user.
    expect(Storage::disk('local')->allFiles())->toHaveCount(1);
    depot();
    get($url)->assertNotFound();
    switchTo($editor);
    $editor->forceFill(['role' => 'freelancer'])->save();
    get($url)->assertForbidden();
    $editor->forceFill(['role' => 'admin'])->save();
    $editor->publications()->detach();
    get($url)->assertNotFound();
});

it('queues a file that is too large to wait for', function () {
    OrderResource::$maxRows = 1;
    [$publication, $editor] = depot();
    order($publication, 'F-1');
    order($publication, 'F-2');
    export(['columns' => ['reference']])->assertRedirect();
    // A second click starts no other.
    export(['columns' => ['reference']])->assertRedirect();

    expect(rowsOf(get(fileOf($editor))->streamedContent()))->toBe([['Reference'], ['F-1'], ['F-2']]);
});

it('plans every part once and in the list\'s order, though a try fails and a record joins the list between them', function () {
    config(['queue.default' => 'database']);
    [$publication] = depot();
    LazyCollection::range(1, 50_001)->chunk(1_000)->each(fn (LazyCollection $numbers) => DB::table('orders')->insert(array_values($numbers->map(fn (int $number): array => [
        'publication_id' => $publication->id, 'reference' => sprintf('F-%05d', $number), 'email' => 'f@example.com',
    ])->all())));
    export(['format' => 'xlsx', 'query' => 'sort=-reference'])->assertRedirect();
    $commands = fn (): array => DB::table('jobs')->orderBy('id')->pluck('payload')->map(function (mixed $payload): object {
        $command = unserialize(textOf(data_get(json_decode(textOf($payload)), 'data.command')));
        assert(is_object($command));

        return $command;
    })->all();
    [$plan] = $commands();
    assert($plan instanceof PlanExport);
    $failures = 0;
    DB::listen(function (QueryExecuted $query) use (&$failures): void {
        if ($failures === 0 && str_starts_with($query->sql, 'insert into') && str_contains($query->sql, 'jobs') && DB::table('jobs')->count() > 51) {
            $failures++;
            throw new RuntimeException('The database went away.');
        }
    });

    $listed = Order::query()->orderByDesc('reference')->pluck('id')->all();
    expect(fn () => app()->call([$plan, 'handle']))->toThrow(RuntimeException::class)->and(DB::table('jobs')->count())->toBe(51);
    order($publication, 'F-99999');
    app()->call([$plan, 'handle']);

    $parts = array_values(array_filter($commands(), fn (object $job): bool => $job instanceof WriteExportPart));
    $read = fn (string $property): array => array_map(fn (WriteExportPart $part): mixed => (new ReflectionProperty($part, $property))->getValue($part), $parts);
    /** @var list<list<int>> $keys */
    $keys = $read('keys');
    expect($read('at'))->toBe(range(0, 50))
        ->and(array_merge(...$keys))->toBe($listed)
        ->and(DB::table('job_batches')->value('total_jobs'))->toBe(52);
});

it('writes the file though the worker that wrote it died', function () {
    config(['queue.default' => 'database']);
    [$publication, $editor] = depot();
    order($publication, 'F-1');
    export(['columns' => ['reference'], 'format' => 'xlsx'])->assertRedirect();
    workOnce();
    workOnce();
    diesAtWork(FinishExport::class);
    work();
    expect($editor->notifications()->count())->toBe(0);
    travel(90)->seconds();
    work();

    expect(told($editor))->toMatchArray(['title' => 'Export ready', 'body' => '1 row exported']);
    get(fileOf($editor))->assertOk();
});

it('comes back past the lock of a worker that died where the queue hands the job out early', function () {
    config(['queue.default' => 'database', 'queue.connections.database.retry_after' => null]);
    [$publication, $editor] = depot();
    order($publication, 'F-1');
    export(['format' => 'xlsx'])->assertRedirect();
    workOnce();
    workOnce();
    diesAtWork(FinishExport::class);
    foreach ([60, 300] as $seconds) {
        expect($editor->notifications()->count())->toBe(0);
        travel($seconds)->seconds();
        work();
    }

    expect(told($editor)['title'])->toBe('Export ready');
});

it('tells its user once, though the last job fails first and is handed out twice', function () {
    config(['queue.default' => 'database']);
    [$publication, $editor] = depot();
    order($publication, 'F-1');
    export(['format' => 'xlsx'])->assertRedirect();
    workOnce();
    workOnce();
    $copy = array_diff_key((array) DB::table('jobs')->sole(), ['id' => 0]);
    failsToTell();
    work();
    expect($editor->notifications()->count())->toBe(0);
    travel(30)->seconds();
    work();
    DB::table('jobs')->insert($copy);
    work();

    expect(told($editor)['title'])->toBe('Export ready')->and(DB::table('jobs')->count())->toBe(0);
    get(fileOf($editor))->assertOk();
});

it('says that there is no file, though the disk is down and the first try to say so fails', function () {
    config(['queue.default' => 'database']);
    [$publication, $editor] = depot();
    order($publication, 'F-1');
    export(['format' => 'xlsx'])->assertRedirect();
    workOnce();
    Storage::set('local', Mockery::mock(FilesystemAdapter::class, fn (MockInterface $disk) => $disk->shouldReceive('put', 'delete', 'deleteDirectory')->andThrow(new RuntimeException('The disk is down.'))));
    failsToTell();
    foreach (range(1, 4) as $try) {
        expect($editor->notifications()->count())->toBe(0);
        work();
        travel(30)->seconds();
    }

    expect(told($editor)['title'])->toBe('Export failed')->and(DB::table('jobs')->count())->toBe(0);
});

it('writes a file without a row', function () {
    [, $editor] = depot();
    export(['format' => 'xlsx', 'query' => 'search=nothing'])->assertRedirect();

    expect(told($editor))->toMatchArray(['title' => 'Export ready', 'body' => '0 rows exported']);
    get(fileOf($editor))->assertOk();
});

it('keeps a file for the panel\'s days alone', function () {
    [$publication, $editor] = depot();
    order($publication, 'F-1');
    export(['format' => 'xlsx']);
    $url = fileOf($editor);
    Date::setTestNow(now()->addDays(2)->addMinute());
    get($url)->assertStatus(410)->assertSee('2 days');
    touch(Storage::disk('local')->path(Storage::disk('local')->allFiles()[0]), now()->subDays(3)->getTimestamp());
    artisan('halogen:prune');
    expect(Storage::disk('local')->allFiles())->toBe([]);
});

it("tells of a file on the panel's own host, which the bell of another panel may show", function () {
    config(['queue.default' => 'database']);
    tenantPanel(fn (Panel $panel) => $panel->path('/')->domain('quay.test')->databaseNotifications()->resources([OrderResource::class, PackerResource::class]), 'quay');
    [$publication, $editor] = depot();
    order($publication, 'F-1');
    from('http://quay.test/forge/orders')->post('http://quay.test/forge/orders/exports', ['format' => 'xlsx'], ['X-Inertia' => 'true', 'X-Inertia-Version' => version('quay')])->assertRedirect('http://quay.test/forge/orders');
    work();

    expect(fileOf($editor))->toStartWith('http://quay.test/forge/orders/exports/');
    get(fileOf($editor))->assertOk();
});

it('stops the queue where the user lost their access since', function (Closure $lose) {
    [$publication, $editor] = depot();
    order($publication, 'F-1');
    config(['queue.default' => 'database']);
    export(['format' => 'xlsx']);
    $lose($editor);
    work();

    expect(told($editor))->toMatchArray(['title' => 'Export failed', 'status' => 'danger'])->and(Storage::disk('local')->allFiles())->toBe([]);
})->with([
    'the export' => [fn (Editor $editor) => $editor->forceFill(['role' => 'freelancer'])->save()],
    'the panel' => [fn (Editor $editor) => $editor->forceFill(['role' => 'reader'])->save()],
    'the tenant' => [fn (Editor $editor) => $editor->publications()->detach()],
    'a column of it' => [fn (Editor $editor) => $editor->forceFill(['role' => 'editor'])->save()],
]);

it('exports related records within their owner', function () {
    [$publication] = depot();
    $issue = DepotIssue::query()->create(['publication_id' => $publication->id, 'title' => 'June']);
    order($publication, 'F-1', ['issue_id' => $issue->id]);
    order($publication, 'F-2', ['issue_id' => $issue->id]);
    order($publication, 'F-3');
    $list = "forge/issues/{$issue->id}/relations/orders";
    expect(array_column((array) data_get(manager("/depot/forge/issues/{$issue->id}/edit?relation=orders", 'orders'), 'resource.table.headerActions'), 'name'))->toBe(['create', 'import', 'export']);

    expect(streamed(export(['columns' => ['reference'], 'query' => 'orders[search]=F-2'], $list)))->toBe([['Reference'], ['F-2']]);
    export([], $list)->assertSessionHasErrors('columns');
    $other = DepotIssue::query()->create(['publication_id' => publication('mill')->id, 'title' => 'June']);
    export([], "forge/issues/{$other->id}/relations/orders")->assertNotFound();
});

it('loads the values of a column in one call for the batch', function () {
    $calls = 0;
    $order = new Columns(Order::class);
    OrderResource::$table = function () use ($order, &$calls): Table {
        return Table::make([TextColumn::make($order->reference), TextColumn::loaded('stock', function (Collection $orders) use (&$calls): array {
            $calls++;

            return array_fill_keys($orders->modelKeys(), 7);
        })])->defaultSort($order->reference)->toolbarActions([ExportBulkAction::make()]);
    };
    [$publication] = depot();
    order($publication, 'F-1');
    order($publication, 'F-2');

    $rows = streamed(export(['format' => 'csv', 'columns' => ['reference', 'stock']]));
    expect(array_slice($rows, 1))->toBe([['F-1', '7'], ['F-2', '7']])->and($calls)->toBe(1);
});
