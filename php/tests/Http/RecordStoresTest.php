<?php

declare(strict_types=1);

use Halogen\Action\DeleteBulkAction;
use Halogen\Action\ReplicateAction;
use Halogen\Eloquent\Columns;
use Halogen\Events\RecordCreated;
use Halogen\Events\RecordDeleted;
use Halogen\Events\RecordUpdated;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\RecordAbility;
use Halogen\Schema\Status;
use Halogen\Stores\RecordStore;
use Halogen\Stores\StoreConnection;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Halogen\Testing\Reply;
use Halogen\Testing\StoreFixtures;
use Halogen\Tests\Fixtures\Kiosk\Flyer;
use Halogen\Tests\Fixtures\Kiosk\FlyerResource;
use Halogen\Tests\Fixtures\Kiosk\FlyerStore;
use Halogen\Tests\Fixtures\Kiosk\Reprint;
use Halogen\Tests\Fixtures\Kiosk\ReprintSelected;
use Halogen\Tests\KioskTestCase;
use Halogen\Tests\WireTestCase;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Storage;
use Illuminate\Testing\TestResponse;
use PHPUnit\Framework\ExpectationFailedException;

use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\post;

uses(KioskTestCase::class);

/** @return array{name: string, title: string, copies: int, photo: mixed} */
function flyerForm(string $name, string $title, int $copies = 100, mixed $photo = null): array
{
    return ['name' => $name, 'title' => $title, 'copies' => $copies, 'photo' => $photo];
}

/**
 * @param  list<string>  $keys
 * @param  array{string, list<string>}|null  $search
 */
function flyerFixtures(array $keys = ['gala', 'expo', 'fair'], ?array $search = ['FAI', ['fair']], string $outside = 'hidden'): StoreFixtures
{
    return new StoreFixtures(
        $keys,
        $search,
        sort: 'copies',
        outside: $outside,
        create: new Flyer(flyerForm('fete', 'Fete')),
        update: ['gala', fn (Flyer $flyer): Flyer => $flyer->fill(['name' => 'gala-2027'])],
    );
}

/**
 * What a start refuses of a resource over the store.
 *
 * @param  RecordStore<Flyer>  $store
 * @return list<string>
 */
function storeProblems(RecordStore $store, FlyerDesk $resource): array
{
    app()->instance($store::class, $store);
    $resource->on($store::class);

    return array_map(fn (string $problem): string => str_replace([$resource::class, $store::class], ['Desk', 'Store'], $problem), startProblems([$resource]));
}

/** @extends Halogen\Resource<Flyer> */
class FlyerDesk extends Resource
{
    protected string $model = Flyer::class;

    /** @param class-string<RecordStore<Flyer>> $store */
    public function on(string $store): void
    {
        $this->recordStore = $store;
    }

    public function form(Columns $flyer): Form
    {
        return Form::make([TextInput::make($flyer->title)]);
    }

    public function table(Columns $flyer): Table
    {
        return Table::make([TextColumn::make($flyer->title)]);
    }
}

/** @extends RecordStore<Flyer> */
class ReadOnlyFlyers extends RecordStore
{
    protected string $model = Flyer::class;

    public function records(SourceQuery $query): SourcePage
    {
        return new SourcePage([]);
    }

    public function sortable(Columns $flyer): array
    {
        return [$flyer->name];
    }
}

it('lists, sorts and finds the records of a store', function () {
    /** @var KioskTestCase $this */
    FlyerStore::print('gala', ['copies' => 300]);
    FlyerStore::print('expo', ['copies' => 100]);
    FlyerStore::print('fair', ['copies' => 100]);
    FlyerStore::print('hidden', ['title' => 'Secret']);
    $flyers = $this->flyers();
    $copies = (new Columns(Flyer::class))->copies;

    $list = $flyers->index();
    expect($list->recordKeys())->toBe(['expo', 'fair'])->and($list->prop('records.total'))->toBe(3)
        ->and($list->prop('resource.recordRouteKeyName'))->toBe('name')
        ->and($flyers->sort($copies)->index()->recordKeys())->toBe(['expo', 'fair'])
        ->and($flyers->sort($copies, SortDirection::Descending)->index()->recordKeys())->toBe(['gala', 'expo'])
        ->and($flyers->search('GAL')->index()->recordKeys())->toBe(['gala']);
    $list->assertRecordAllowed(RecordAbility::Update, 'expo');
    expect($flyers->show('gala')->prop('record.copies'))->toBe(300);
    $flyers->show('hidden')->assertNotFound();
    $flyers->edit('hidden')->assertNotFound();
});

it('creates, updates and deletes a record of a store', function () {
    /** @var KioskTestCase $this */
    Event::fake([RecordCreated::class, RecordUpdated::class, RecordDeleted::class]);
    $flyers = $this->flyers();

    $flyers->store(flyerForm('gala', 'Spring gala'))->assertRedirect('/kiosk/flyers/gala/edit');
    expect(FlyerStore::$flyers['gala'])->toMatchArray(['title' => 'Spring gala', 'copies' => 100, 'revision' => 1]);
    KioskTestCase::assertActivityLogged('created', new Flyer(['name' => 'gala']), panel: 'kiosk');
    Event::assertDispatched(RecordCreated::class, fn (RecordCreated $event): bool => $event->record->getKey() === 'gala');

    // A new name moves the record, whose page has another URL then.
    $flyers->update('gala', flyerForm('gala-2027', 'Spring gala'), etag('gala', 'r1'))->assertRedirect('/kiosk/flyers/gala-2027/edit');
    expect(array_keys(FlyerStore::$flyers))->toBe(['gala-2027'])->and(FlyerStore::$calls)->toContain('update gala r1');
    Event::assertDispatched(RecordUpdated::class, fn (RecordUpdated $event): bool => $event->record->getKey() === 'gala-2027' && $event->changes['name'] === 'gala-2027');

    FlyerStore::print('taken');
    $flyers->update('gala-2027', flyerForm('taken', 'Spring gala'))->assertInvalid(['name' => 'Another flyer has this name.']);
    $flyers->callAction('delete', 'gala-2027')->assertRedirect();
    expect(array_keys(FlyerStore::$flyers))->toBe(['taken']);
    Event::assertDispatched(RecordDeleted::class, fn (RecordDeleted $event): bool => ! $event->record->exists);
});

it('reaches a record whose key has the marks of an address', function () {
    /** @var KioskTestCase $this */
    FlyerStore::print('gala #50%?');
    $flyers = $this->flyers();

    expect($flyers->show('gala #50%?')->prop('record.name'))->toBe('gala #50%?');
    $flyers->update('gala #50%?', flyerForm('gala #50%?', 'Mine'))->assertRedirect('/kiosk/flyers/gala%20%2350%25%3F/edit');
    $flyers->callAction('delete', 'gala #50%?')->assertRedirect();
    expect(FlyerStore::$flyers)->toBe([]);
});

it('asks the policy about each write', function () {
    /** @var KioskTestCase $this */
    FlyerStore::print('gala');
    $flyers = $this->flyers('editor');

    $flyers->store(flyerForm('expo', 'Expo'))->assertRedirect();
    $flyers->update('gala', flyerForm('gala', 'Mine'))->assertRedirect();
    $flyers->callAction('delete', 'gala')->assertForbidden();
    expect(FlyerStore::$flyers)->toHaveCount(1)->and(FlyerStore::$flyers['gala']['title'])->toBe('Gala');
});

it('refuses a stale save with what the store holds', function () {
    /** @var KioskTestCase $this */
    FlyerStore::print('gala');
    $flyers = $this->flyers();
    expect($flyers->edit('gala')->prop('record.$version'))->toBe(etag('gala', 'r1'));
    FlyerStore::print('gala', ['title' => 'Theirs', 'revision' => 2]);

    $flyers->update('gala', flyerForm('gala', 'Mine'), etag('gala', 'r1'));
    expect(session('inertia.flash_data.conflict'))->not->toBeNull()
        ->and(data_get(wire(session('inertia.flash_data.conflict')), 'version'))->toBe(etag('gala', 'r2'))
        ->and(data_get(wire(session('inertia.flash_data.conflict')), 'theirs.title'))->toBe('Theirs')
        ->and(FlyerStore::$flyers['gala']['title'])->toBe('Theirs');
});

it('refuses a save that another overtakes as the store writes', function () {
    /** @var KioskTestCase $this */
    FlyerStore::print('gala');
    $flyers = $this->flyers();
    FlyerResource::$hook = function (string $hook): void {
        $hook !== 'beforeSave' ?: FlyerStore::print('gala', ['title' => 'Theirs', 'revision' => 2]);
    };

    $flyers->update('gala', flyerForm('gala', 'Mine'), etag('gala', 'r1'));
    expect(data_get(wire(session('inertia.flash_data.conflict')), 'version'))->toBe(etag('gala', 'r2'))
        ->and(FlyerStore::$flyers['gala']['title'])->toBe('Theirs');
});

it('keeps the uploads of a write that the store took, and deletes those of one that it refused', function () {
    /** @var KioskTestCase $this */
    $flyers = $this->flyers();
    $upload = fn (): mixed => post('/kiosk/uploads?resource=flyers&field=photo', ['file' => sent(png())], ['Accept' => 'application/json'])->assertOk()->json('token');
    $stored = fn (): array => Storage::disk('local')->files('flyers');

    FlyerStore::$isDown = true;
    $flyers->store(flyerForm('gala', 'Gala', photo: $upload()))->assertServerError();
    expect(FlyerStore::$flyers)->toBe([])->and($stored())->toBe([]);

    // The store keeps the record whatever a hook does next, so the record keeps its file.
    FlyerStore::$isDown = false;
    FlyerResource::$hook = fn (string $hook) => $hook !== 'afterCreate' ?: throw new RuntimeException('The printer is on fire.');
    $flyers->store(flyerForm('gala', 'Gala', photo: $upload()))->assertServerError();
    expect(FlyerStore::$flyers['gala']['photo'])->toBe($stored()[0]);

    FlyerResource::$hook = null;
    $first = $stored()[0];
    $flyers->update('gala', flyerForm('gala', 'Gala', photo: $upload()))->assertSessionHasNoErrors();
    expect($stored())->toHaveCount(1)->and(in_array($first, $stored(), true))->toBeFalse();
    $flyers->callAction('delete', 'gala')->assertRedirect();
    expect($stored())->toBe([]);
});

it('writes a cell of the list', function () {
    /** @var KioskTestCase $this */
    FlyerStore::print('gala');
    $this->flyers()->updateColumn((new Columns(Flyer::class))->title, 'Autumn gala', 'gala', etag('gala', 'r1'))->assertSessionHasNoErrors();

    expect(FlyerStore::$flyers['gala'])->toMatchArray(['title' => 'Autumn gala', 'revision' => 2]);
});

it('runs an action, and takes its change back', function () {
    /** @var KioskTestCase $this */
    FlyerStore::print('gala');
    $flyers = $this->flyers();

    $undo = $flyers->callAction(Reprint::class, 'gala')->undoUrl();
    expect(FlyerStore::$flyers['gala']['copies'])->toBe(200);
    KioskTestCase::assertActivityLogged('reprint', new Flyer(['name' => 'gala']), panel: 'kiosk');
    post($undo)->assertRedirect();
    expect(FlyerStore::$flyers['gala']['copies'])->toBe(100);

});

it('takes back no change that another followed', function () {
    /** @var KioskTestCase $this */
    FlyerStore::print('gala');
    $undo = $this->flyers()->callAction(Reprint::class, 'gala')->undoUrl();
    FlyerStore::$flyers['gala'] = [...FlyerStore::$flyers['gala'], 'copies' => 5, 'revision' => 9];
    post($undo)->assertRedirect();
    expect(FlyerStore::$flyers['gala']['copies'])->toBe(5);
});

it('runs a bulk action on each record, and keeps what the store took where another fails', function () {
    /** @var KioskTestCase $this */
    FlyerStore::print('expo');
    FlyerStore::print('fair', ['title' => 'Jammed']);
    FlyerStore::print('gala');
    FlyerStore::print('hidden', ['title' => 'Secret']);
    $flyers = $this->flyers();

    $flyers->callBulkAction(ReprintSelected::class, ['expo', 'fair', 'gala', 'hidden']);
    expect(array_column(FlyerStore::$flyers, 'copies', 'name'))->toEqual(['expo' => 200, 'fair' => 100, 'gala' => 200, 'hidden' => 100]);
    FlyerStore::print('posted', ['copies' => 1000]);
    $flyers->callBulkActionOnMatching('delete', except: ['gala']);
    expect(array_keys(FlyerStore::$flyers))->toEqualCanonicalizing(['gala', 'hidden', 'posted']);
});

it('tells in the activity log which record is gone', function () {
    /** @var KioskTestCase $this */
    FlyerStore::print('expo');
    FlyerStore::print('gala');
    $flyers = $this->flyers();
    $flyers->callAction(Reprint::class, 'gala');
    $flyers->callAction('delete', 'expo');
    FlyerStore::print('gala', ['title' => 'Secret']);
    $rows = data_get(activity(panel: 'kiosk'), 'records.data');

    expect(array_column((array) $rows, 'event'))->toBe(['deleted']);
});

it('answers the programs that read and write a store', function () {
    FlyerStore::print('gala', ['copies' => 300]);
    FlyerStore::print('hidden', ['title' => 'Secret']);
    $token = WireTestCase::token(user('admin'), 'kiosk');
    $api = fn (string $method, string $path, mixed ...$body): TestResponse => WireTestCase::wire($token, $method, "/kiosk/api/flyers{$path}", array_filter($body, is_string(...), ARRAY_FILTER_USE_KEY), ['If-Match' => '*']);

    expect($api('GET', '')->assertOk()->json('data.*.name'))->toBe(['gala']);
    $api('GET', '/hidden')->assertNotFound();
    $api('PATCH', '/gala', title: 'By a script')->assertOk()->assertJsonPath('title', 'By a script');
    $api('POST', '', name: 'expo', title: 'Expo', copies: 5)->assertCreated();
    $api('DELETE', '/gala')->assertNoContent();
    expect(FlyerStore::$calls)->toContain('update gala r1')->and(array_keys(FlyerStore::$flyers))->toBe(['hidden', 'expo']);
    $listed = mcp($token, 'tools/call', ['name' => 'list-records', 'arguments' => ['resource' => 'flyers']], path: '/kiosk/mcp')->assertOk();
    expect($listed->json('result.structuredContent.records.*.key'))->toBe(['expo']);
});

it('asks before the assistant writes to a store, and shows its records on a screen', function () {
    /** @var KioskTestCase $this */
    FlyerStore::print('gala', ['copies' => 300]);
    FlyerStore::print('hidden', ['title' => 'Secret']);
    $this->flyers();
    $gala = ['resource' => 'flyers', 'key' => 'gala'];
    $fake = $this->fakeAssistant(
        Reply::call('get-record', $gala),
        Reply::call('update-record', fn (array $read): array => [...$gala, 'values' => ['title' => 'Summer gala'], 'version' => $read['version']]),
        Reply::text('Renamed.'),
        Reply::call('show-screen', ['title' => 'Flyers', 'parts' => [['type' => 'table', 'resource' => 'flyers'], ['type' => 'record', ...$gala]]]),
        Reply::text('Shown.'),
        Reply::call('show-screen', ['title' => 'Copies', 'parts' => [
            ['type' => 'stats', 'stats' => [['label' => 'Copies', 'resource' => 'flyers', 'aggregate' => 'sum', 'column' => 'copies']]],
            ['type' => 'chart', 'chart' => 'bar', 'resource' => 'flyers', 'aggregate' => 'count', 'by' => 'copies'],
        ]]),
        Reply::text('It can\'t be added up.'),
    );
    $chat = $this->panel('kiosk')->assistant();

    $asked = $chat->send('Rename the gala')->assertProposed('update-record');
    expect(FlyerStore::$flyers['gala']['title'])->toBe('Gala');
    $chat->approve($asked)->assertToolCalled('update-record');
    expect(FlyerStore::$flyers['gala']['title'])->toBe('Summer gala')->and(FlyerStore::$calls)->toContain('update gala r1');

    $shown = $chat->send('Show them')->assertToolCalled('show-screen')->called('tool-output-available', 'show-screen');
    $url = data_get($shown, '0.output.screen.url');
    assert(is_string($url));
    getJson("{$url}/0")->assertOk()->assertJsonPath('table.records.data.*.name', ['gala']);
    getJson("{$url}/1")->assertOk()->assertJsonPath('record.record.title', 'Summer gala');

    $chat->send('Add them up')->assertToolError('show-screen', '');
    $fake->assertPrompted('These records can\'t be aggregated.')->assertNotPrompted('Secret');
});

it('leaves out the pages that the resource has none of', function () {
    /** @var KioskTestCase $this */
    FlyerStore::print('gala');
    $flyers = $this->flyers();
    FlyerResource::$pages = ['view' => false, 'edit' => false, 'create' => false];

    get('/kiosk/flyers/gala')->assertNotFound();
    get('/kiosk/flyers/gala/edit')->assertNotFound();
    get('/kiosk/flyers/create')->assertNotFound();
    $flyers->update('gala', flyerForm('gala', 'Mine'))->assertNotified(Status::Danger);
    expect(FlyerStore::$flyers['gala']['title'])->toBe('Gala');
    $list = $flyers->index();
    expect($list->prop('can.gala'))->toBe(['update', 'delete'])->and($list->prop('recordUrls'))->toBe(['gala' => null])->and($list->prop('canCreate'))->toBeFalse();

    FlyerResource::$pages = ['view' => true, 'edit' => false, 'create' => false];
    expect($flyers->index()->prop('recordUrls'))->toBe(['gala' => 'http://localhost/kiosk/flyers/gala']);
});

it('refuses a resource that asks more than its store does', function () {
    $problems = storeProblems(new ReadOnlyFlyers, new class extends FlyerDesk
    {
        public function table(Columns $flyer): Table
        {
            return Table::make([TextInputColumn::make($flyer->title)->sortable()->searchable()])->recordActions([ReplicateAction::make(), Reprint::class])->toolbarActions([DeleteBulkAction::make()]);
        }

        public function query(Builder $query): Builder
        {
            return $query;
        }

        public function form(Columns $flyer): Form
        {
            return Form::make([TextInput::make($flyer->title)->unique()]);
        }
    });

    expect($problems)->toContain(
        'Desk: table(): sortable() lacks [title], which the table sorts by.',
        "Desk: table(): the table searches, and isSearchable() says that the source doesn't.",
        'Desk: Its Create page needs Store to implement CreatesRecords, or return false from hasCreatePage().',
        'Desk: Its edit page needs Store to implement FindsRecords and UpdatesRecords, or return false from hasEditPage().',
        'Desk: Its View page needs Store to implement FindsRecords, or return false from hasViewPage().',
        'Desk: The column [title], which writes its cells, needs Store to implement FindsRecords and UpdatesRecords, or show it in a TextColumn.',
        'Desk: The action [replicate] needs Store to implement FindsRecords and CreatesRecords, or remove it.',
        'Desk: The action [reprint] needs Store to implement FindsRecords and UpdatesRecords, or remove it.',
        'Desk: The action [delete] needs Store to implement FindsRecords and DeletesRecords, or remove it.',
        'Desk: query() narrows a query: leave the records out in records() and find(). Remove it.',
        'Desk: form(): [title] is unique(), which reads the table of the records. Refuse the value in the store, with a ValidationException.',
    );
});

it('takes a store that only lists, once the resource leaves its pages out', function () {
    expect(storeProblems(new ReadOnlyFlyers, new class extends FlyerDesk
    {
        public function hasCreatePage(): bool
        {
            return false;
        }

        public function hasEditPage(): bool
        {
            return false;
        }

        public function hasViewPage(): bool
        {
            return false;
        }
    }))->toBe([]);
});

it('keeps what a store wrote, and undoes the rest around it', function () {
    $connection = app(StoreConnection::class);
    $ran = [];
    $connection->afterCommit(function () use (&$ran): void {
        $ran[] = 'outside';
    });
    $run = function () use ($connection, &$ran): void {
        $connection->transaction(function () use ($connection, &$ran): void {
            $connection->afterCommit(function () use (&$ran): void {
                $ran[] = 'written';
            });
            $connection->afterRollBack(function () use (&$ran): void {
                $ran[] = 'undone';
            });
            $connection->wrote();
            $connection->afterRollBack(function () use (&$ran): void {
                $ran[] = 'undone later';
            });
            throw new RuntimeException('failed');
        });
    };
    expect($run)->toThrow('failed')->and($ran)->toBe(['outside', 'written', 'undone later']);
    expect(fn () => $connection->select('select 1'))->toThrow('no table that a query reads');
    expect(fn () => app(FlyerResource::class)->scopedQuery()->where('copies', 1)->get())->toThrow(LogicException::class);
});

it('checks a store that conforms, and tells what one gets wrong', function () {
    foreach (['expo' => 100, 'fair' => 100, 'gala' => 300] as $name => $copies) {
        FlyerStore::print($name, ['copies' => $copies]);
    }
    FlyerStore::print('hidden', ['title' => 'Secret']);

    foreach ([
        'lists other records than those of the fixtures' => flyerFixtures(keys: ['gala', 'expo', 'other']),
        'finds for the search [FAI] other records' => flyerFixtures(search: ['FAI', []]),
        'searches: give the fixtures `search`' => flyerFixtures(search: null),
        'which the user may not see' => flyerFixtures(outside: 'expo'),
    ] as $message => $wrong) {
        expect(fn () => KioskTestCase::assertStoreConforms(new FlyerStore, $wrong))->toThrow(ExpectationFailedException::class, $message);
    }
    KioskTestCase::assertStoreConforms(new FlyerStore, flyerFixtures());
    expect(array_keys(FlyerStore::$flyers))->toBe(['expo', 'fair', 'hidden', 'fete']);
});
