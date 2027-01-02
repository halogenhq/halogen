<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Events\ImportEnd;
use Halogen\Events\ImportEnded;
use Halogen\Events\ImportStarted;
use Halogen\Form\Form;
use Halogen\Form\KeyValue;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\Imports\RowImport;
use Halogen\Panel;
use Halogen\Tests\DepotTestCase;
use Halogen\Tests\Fixtures\Depot\DepotIssue;
use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Tests\Fixtures\Depot\OrderResource;
use Halogen\Tests\Fixtures\Depot\OrderStatus;
use Halogen\Tests\Fixtures\Depot\PackerResource;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\MigratedTables;
use Illuminate\Cache\ArrayStore;
use Illuminate\Cache\Repository;
use Illuminate\Contracts\Cache\Repository as Cache;
use Illuminate\Database\QueryException;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Str;
use Illuminate\Testing\TestResponse;
use OpenSpout\Common\Entity\Cell;
use OpenSpout\Common\Entity\Cell\FormulaCell;
use OpenSpout\Common\Entity\Row;
use OpenSpout\Common\Entity\Style\Style;
use OpenSpout\Writer\XLSX\Options;
use OpenSpout\Writer\XLSX\Writer;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\assertDatabaseCount;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\postJson;

uses(DepotTestCase::class);

/** @param string|array<mixed> $file A text, or the rows of a workbook. */
function contents(string|array $file): string
{
    /** @var string|list<list<string>> $file */
    return is_array($file) ? workbook($file) : $file;
}

/** @return list<list<string>> The rows of the file that the bell offers. */
function failed(Editor $editor): array
{
    return rowsOf((string) get(fileOf($editor))->assertOk()->assertDownload('orders-failures.csv')->getContent());
}

it('offers its columns, and an example of the file', function () {
    depot('editor');
    $importer = data_get(wire(propsOf(get('/depot/forge/orders'), 'ResourcesIndexProps')), 'resource.table.importer');
    expect(array_slice((array) data_get($importer, 'columns'), 0, 4))->toBe([
        ['label' => 'Reference', 'name' => 'reference', 'example' => 'F-1', 'guesses' => ['Order no.'], 'requiredMapping' => true],
        ['label' => 'Email', 'name' => 'email', 'example' => 'ann@example.com', 'requiredMapping' => true],
        ['label' => 'Total', 'name' => 'total'],
        ['label' => 'Packed by', 'name' => 'packer_id'],
    ])->and(data_get($importer, 'maxRows'))->toBe(6)->and(data_get($importer, 'options.0.name'))->toBe('gifts');

    $example = get('/depot/forge/orders/imports/example')->assertOk()->assertDownload('orders-example.csv');
    expect(rowsOf((string) $example->getContent())[1])->toBe(['F-1', 'ann@example.com', '', '', '', '', '', '', '']);
    depot('freelancer');
    get('/depot/forge/orders/imports/example')->assertForbidden();
    import("Reference,Email\nF-1,a@example.com")->assertForbidden();
    expect(data_get(wire(propsOf(get('/depot/forge/orders'), 'ResourcesIndexProps')), 'resource.table.importer'))->toBeNull();
});

it('creates and updates records through the form, and tells of the rows that fail', function () {
    Event::fake([ImportStarted::class, ImportEnded::class]);
    [$publication, $editor] = depot();
    $kept = order($publication, 'F-1', ['note' => 'Fragile', 'total' => 5, 'is_gift' => false]);
    order($publication, 'F-9', ['status' => OrderStatus::Sent]);
    $csv = implode("\r\n", [
        'order no.;Email;Total;Packed by;Sent on;Tags;Note;Cost',
        'f-1;new@example.com;1 200;Ada Lovelace;2026-12-01;a, b;;5',
        '"F-2";"=1+1@example.com";7;Nobody else;;;;5',
        '',
        'F-3;c@example.com;;;;;"say ""hi""; now";',
        'F-9;d@example.com;;;;;;8',
        'F-4;nope;many;;;;;9',
    ]);

    import($csv, ['options' => '{"gifts":true}'])->assertRedirect('http://localhost/depot/forge/orders');
    expect(runsOf()[0]['notification'] ?? null)->toBe(told($editor));

    expect($kept->refresh()->only('reference', 'email', 'total', 'packer_id', 'tags', 'note', 'is_gift', 'cost'))
        ->toBe(['reference' => 'F-1', 'email' => 'new@example.com', 'total' => 1200, 'packer_id' => $editor->id, 'tags' => ['a', 'b'], 'note' => 'Fragile', 'is_gift' => false, 'cost' => 5]);
    $created = Order::query()->where('reference', 'F-3')->sole();
    expect($created->only('publication_id', 'note', 'is_gift', 'status'))->toBe(['publication_id' => $publication->id, 'note' => 'say "hi"; now', 'is_gift' => true, 'status' => OrderStatus::Open]);
    expect(Order::query()->pluck('reference')->sort()->values()->all())->toBe(['F-1', 'F-3', 'F-9'])
        ->and(told($editor))->toMatchArray(['title' => 'Import finished', 'body' => '2 rows imported. 3 rows failed.', 'status' => 'warning']);

    $rows = failed($editor);
    expect(array_column($rows, 0))->toBe(['order no.', 'F-2', 'F-9', 'F-4'])
        ->and($rows[0])->toBe(['order no.', 'Email', 'Total', 'Packed by', 'Sent on', 'Tags', 'Note', 'Error'])
        ->and($rows[1])->toBe(['F-2', "'=1+1@example.com", '7', 'Nobody else', '', '', '', 'No record matches "Nobody else" in the Packed by column'])
        ->and(end($rows[2]))->toBe('It left the depot.')
        ->and(end($rows[3]))->toContain('email');
    assertDatabaseCount('halogen_import_rows', 0);
    expect(Storage::disk('local')->allFiles())->toHaveCount(1);
    Event::assertDispatched(fn (ImportStarted $event): bool => $event->rows === 5 && $event->actor === $editor->id && $event->resource === OrderResource::class);
    Event::assertDispatched(fn (ImportEnded $event): bool => [$event->written, $event->failed, $event->end] === [2, 3, ImportEnd::Finished]);

    // Nobody else has the file, and its user has it for the panel's days.
    $url = fileOf($editor);
    depot();
    get($url)->assertNotFound();
    switchTo($editor);
    Date::setTestNow(now()->addDays(3));
    get($url)->assertStatus(410);
});

it('writes no row that several records match', function () {
    [$publication, $editor] = depot();
    order($publication, 'F-1');
    order($publication, 'F-1');
    $namesake = editor($publication);
    $namesake->forceFill(['name' => $editor->name])->save();
    import("Reference,Email,Packed by\nF-1,new@example.com,\nF-2,b@example.com,Ada Lovelace\nF-3,c@example.com,");

    expect(Order::query()->orderBy('id')->pluck('email', 'id')->values()->all())->toBe(['f-1@example.com', 'f-1@example.com', 'c@example.com'])
        ->and(array_column(array_slice(failed($editor), 1), 3))->toBe(['Several records match this row', 'Several records match "Ada Lovelace" in the Packed by column']);
});

it('gives the reason of a failed row without the value of a sensitive column', function () {
    OrderResource::$hidesPacker = true;
    [$publication, $editor] = depot();
    editor($publication)->forceFill(['name' => $editor->name])->save();
    import("Reference,Email,Packed by\nF-1,a@example.com,Nobody else\nF-2,b@example.com,Ada Lovelace");

    expect(failed($editor))->toBe([
        ['Reference', 'Email', 'Error'],
        ['F-1', 'a@example.com', 'No record matches "•••" in the Packed by column'],
        ['F-2', 'b@example.com', 'Several records match "•••" in the Packed by column'],
    ]);
});

it('takes back its file of failed rows', function () {
    [, $editor] = depot();
    import("Reference,Email,Packed by,Note\nF-1,=1+1@example.com,Nobody else,'=2\nF-2,nope,,-");
    $corrected = str_replace('Nobody else', 'Ada Lovelace', (string) get(fileOf($editor))->getContent());
    $editor->notifications()->delete();
    import($corrected);

    expect(Order::query()->sole()->only('reference', 'email', 'note'))->toBe(['reference' => 'F-1', 'email' => '=1+1@example.com', 'note' => '=2'])
        ->and(failed($editor))->toBe([
            ['Reference', 'Email', 'Packed by', 'Note', 'Error'],
            ['F-2', 'nope', '', "'-", 'The email field must be a valid email address.'],
        ]);
});

it('leaves out the old reasons of a file made in another language', function () {
    [, $editor] = depot();
    import("Reference,Email,Lỗi\nF-1,nope,Trường email phải là một địa chỉ email hợp lệ.");

    expect(failed($editor))->toBe([
        ['Reference', 'Email', 'Error'],
        ['F-1', 'nope', 'The email field must be a valid email address.'],
    ]);
});

it('keeps to the tenant and to what the user sees', function () {
    [$publication, $editor] = depot('editor');
    $mill = publication('mill');
    $foreign = order($mill, 'F-1');
    import("reference,email,cost,Packed by\nF-1,a@example.com,99,Grace\n");
    expect($foreign->refresh()->email)->toBe('f-1@example.com')->and(data_get(told($editor), 'body'))->toBe('0 rows imported. 1 row failed.');

    editor($mill)->update(['name' => 'Grace']);
    $editor->notifications()->delete();
    import("reference,email,cost,Packed by\nF-1,a@example.com,99,Grace\nF-2,b@example.com,99,\n");
    expect(Order::query()->where('publication_id', $publication->id)->get()->map->only('reference', 'cost', 'packer_id')->all())
        ->toBe([['reference' => 'F-2', 'cost' => null, 'packer_id' => null]]);
});

it('follows the mapping that the user chose', function () {
    [, $editor] = depot();
    import("Email,Contact,Ref\nx@example.com,a@example.com,F-1\n", ['mapping' => ['reference' => 'Ref', 'email' => 'Contact', 'note' => '']]);
    expect(Order::query()->sole()->email)->toBe('a@example.com')->and(data_get(told($editor), 'body'))->toBe('1 row imported.');
    import("Email,Ref\nx@example.com,F-1\n", ['mapping' => ['email' => 'Email']])->assertSessionHasErrors(['mapping.reference' => 'Choose the file\'s column for Reference']);
    import("Email,Ref\nx@example.com,F-1\n", ['mapping' => ['reference' => 'Gone']])->assertSessionHasErrors('mapping.reference');
    import("Email,Ref,Ref\nx@example.com,F-1,F-2\n", ['mapping' => ['reference' => 'Ref']])->assertSessionHasErrors(['mapping.reference' => 'The file has several "Ref" columns. Rename all but one.']);
});

it('reads the files that programs write', function (string|array $file) {
    depot();
    import(contents($file));
    expect(Order::query()->sole()->only('reference', 'email', 'note'))->toBe(['reference' => 'F-1', 'email' => 'a@example.com', 'note' => 'Café']);
})->with([
    'UTF-8 with its mark' => ["\u{FEFF}Reference\tEmail\tNote\nF-1\ta@example.com\tCafé"],
    'UTF-16' => ["\xFF\xFE".mb_convert_encoding("Reference|Email|Note\r\nF-1|a@example.com|Café\r\n", 'UTF-16LE', 'UTF-8')],
    'Windows-1252' => [mb_convert_encoding("Reference;Email;Note\r\nF-1;a@example.com;Café\r\n", 'Windows-1252', 'UTF-8')],
    'a workbook' => [[['Reference', 'Email', 'Note'], ['F-1', 'a@example.com', 'Café'], ['', '', '']]],
]);

it('reads the cells of a workbook as their values', function () {
    depot();
    import(workbook([['Reference', 'Email', 'Total', 'Sent on', 'Note'], [1234567, 'a@example.com', 12.0, Cell::fromValue(new DateTimeImmutable('2026-12-01'), new Style(format: 'yyyy-mm-dd')), new FormulaCell('=1+1')]]), name: 'orders.xlsx');
    expect(Order::query()->sole()->only('reference', 'total', 'note'))->toBe(['reference' => '1234567', 'total' => 12, 'note' => '2'])
        ->and(Order::query()->sole()->sent_on?->toDateString())->toBe('2026-12-01');
});

it('reads a time in the reader\'s zone, and an option by its label', function () {
    [$publication] = depot();
    config(['queue.default' => 'database', 'app.timezone' => 'Asia/Ho_Chi_Minh']);
    order($publication, 'F-1', ['status' => OrderStatus::Open]);
    import(workbook([['Reference', 'Email', 'Status', 'Paid at'], ['F-1', 'a@example.com', 'SENT', Cell::fromValue(new DateTimeImmutable('2026-12-07 16:05:00'), new Style(format: 'yyyy-mm-dd hh:mm'))]]), name: 'orders.xlsx');
    // A worker has no reader.
    config(['app.timezone' => 'UTC']);
    work();

    expect(Order::query()->sole()->status)->toBe(OrderStatus::Sent)
        ->and(Order::query()->sole()->paid_at?->toIso8601ZuluString())->toBe('2026-12-07T09:05:00Z');
});

it('reads the pairs that an export wrote, and never as a list', function () {
    [, $editor] = depot();
    app()->bind(OrderResource::class, fn (): OrderResource => new class extends OrderResource
    {
        public function form(Columns $order): Form
        {
            return Form::make([TextInput::make($order->reference), TextInput::make($order->email), KeyValue::make($order->tags)]);
        }

        public function import(Columns $order): Importer
        {
            return Importer::make([ImportColumn::make($order->reference), ImportColumn::make($order->email), ImportColumn::make($order->tags)]);
        }
    });
    import("Reference,Email,Tags\nF-1,a@example.com,\"{\"\"Color\"\":\"\"Red, blue\"\",\"\"Size\"\":\"\"M\"\"}\"\nF-2,b@example.com,\"Color, Size\"");

    // MySQL stores the keys of a JSON object in an order of its own.
    expect(Order::query()->pluck('tags', 'reference')->all())->toEqual(['F-1' => ['Color' => 'Red, blue', 'Size' => 'M']])
        ->and(array_column(failed($editor), 0))->toBe(['Reference', 'F-2']);
});

it('refuses a file before it queues anything', function (string|array $file, string $error) {
    depot();
    import(contents($file))->assertSessionHasErrors(['file' => $error]);
    expect(Order::query()->count())->toBe(0)->and(Storage::disk('local')->allFiles())->toBe([]);
})->with([
    'a program' => ["MZ\x90\x00\x03\x00", "Couldn't read this file. Choose a CSV or Excel file."],
    'a broken workbook' => ["PK\x03\x04nothing", "Couldn't read this file. Choose a CSV or Excel file."],
    'an open quote' => ["Reference,Email\n\"F-1,a@example.com", "Couldn't read this file. Choose a CSV or Excel file."],
    'a header alone' => ["Reference,Email\n", 'The file is empty. Choose another one.'],
    'too many rows' => ["Reference,Email\n".str_repeat("F,a@example.com\n", 7), 'The file has over 6 rows. Split it and import each part.'],
    'too many columns' => [str_repeat('a,', 201)."\nb", 'The file has over 200 columns. Remove some.'],
    'too many rows of a workbook' => [[['Reference', 'Email'], ...array_fill(0, 7, ['F', 'a@example.com'])], 'The file has over 6 rows. Split it and import each part.'],
]);

it('takes a cell of any length', function () {
    depot();
    $note = str_repeat('é', 40_000);
    import("Reference,Email,Note\nF-1,a@example.com,{$note}");

    expect(Order::query()->sole()->note)->toBe($note);
});

it('counts the text of every cell as unpacked', function () {
    depot();
    OrderResource::$maxBytes = 20_000;
    $path = (string) tempnam(sys_get_temp_dir(), 'xlsx');
    $writer = new Writer(new Options(SHOULD_USE_INLINE_STRINGS: false));
    $writer->openToFile($path);
    $writer->addRows([Row::fromValues(['Reference', 'Email']), Row::fromValues(['F-1', str_repeat('a', 30_000)])]);
    $writer->close();
    // Ten cells show the one shared string.
    $archive = new ZipArchive;
    $archive->open($path);
    $cells = implode('', array_map(fn (string $column): string => "<c r=\"{$column}2\" t=\"s\"><v>3</v></c>", range('B', 'K')));
    $archive->addFromString('xl/worksheets/sheet1.xml', (string) preg_replace('~<c r="B2".*?</c>~', $cells, (string) $archive->getFromName('xl/worksheets/sheet1.xml'), count: $shared));
    $archive->close();
    expect($shared)->toBe(1);

    import((string) file_get_contents($path))->assertSessionHasErrors(['file' => 'The file is larger than 1 MB once opened. Split it.']);
});

it('counts what a workbook unpacks to', function () {
    depot();
    OrderResource::$maxBytes = 20_000;
    $path = (string) tempnam(sys_get_temp_dir(), 'zip');
    $archive = new ZipArchive;
    $archive->open($path, ZipArchive::OVERWRITE);
    $archive->addFromString('xl/workbook.xml', str_repeat(' ', 1_000_000));
    $archive->close();
    import((string) file_get_contents($path))->assertSessionHasErrors(['file' => 'The file is larger than 1 MB once opened. Split it.']);
    import(str_repeat('a', 20_001))->assertSessionHasErrors(['file' => 'The file is over 1 MB. Split it and import each part.']);
});

it('refuses options, no file and too many tries', function () {
    depot();
    import("Reference,Email\nF-1,a@example.com", ['options' => '{"gifts":"sometimes"}'])->assertSessionHasErrors('options.gifts');
    postJson('/depot/forge/orders/imports')->assertJsonValidationErrors('file');
    postJson('/depot/forge/orders/imports', ['options' => 'nope'])->assertBadRequest();
    postJson('/depot/forge/orders/imports');
    postJson('/depot/forge/orders/imports');
    postJson('/depot/forge/orders/imports')->assertTooManyRequests();
});

it('writes no row twice where a job runs again', function () {
    [$publication, $editor] = depot();
    config(['queue.default' => 'database']);
    OrderResource::$fails = 'c@example.com';
    import("Reference,Email\nF-1,nope\nF-2,b@example.com\nF-3,a@example.com\nF-4,c@example.com");
    work();
    expect(Order::query()->pluck('reference')->all())->toBe(['F-2', 'F-3'])->and($editor->notifications()->count())->toBe(0);
    // The first try's records stay, for the next one to skip.
    Order::query()->update(['note' => 'once']);
    OrderResource::$fails = null;
    Date::setTestNow(now()->addMinutes(5));
    work();

    expect(Order::query()->orderBy('reference')->pluck('note', 'reference')->all())->toBe(['F-2' => 'once', 'F-3' => 'once', 'F-4' => null])
        ->and(data_get(told($editor), 'body'))->toBe('3 rows imported. 1 row failed.')
        ->and($publication->exists)->toBeTrue();
    assertDatabaseCount('halogen_import_rows', 0);
});

it('writes the rows around one that the database or the application refuses', function () {
    [, $editor] = depot();
    config(['queue.default' => 'database']);
    Exceptions::fake();
    Order::creating(function (Order $order): void {
        match ($order->email) {
            'b@example.com' => $order->setRawAttributes(['reference' => null] + $order->getAttributes()),
            'c@example.com' => throw new RuntimeException('courier.pem: No such file or directory'),
            default => null,
        };
    });
    import("Reference,Email\nF-1,a@example.com\nF-2,b@example.com\nF-3,c@example.com\nF-4,d@example.com\nF-5,e@example.com");
    work();

    expect(Order::query()->orderBy('reference')->pluck('reference')->all())->toBe(['F-1', 'F-4', 'F-5'])
        ->and(told($editor))->toMatchArray(['title' => 'Import finished', 'body' => '3 rows imported. 2 rows failed.'])
        ->and(array_slice(failed($editor), 1))->toBe([
            ['F-2', 'b@example.com', 'Something went wrong with this row'],
            ['F-3', 'c@example.com', 'Something went wrong with this row'],
        ]);
    // The log has what the user mustn't see.
    Exceptions::assertReported(QueryException::class);
    Exceptions::assertReported(fn (RuntimeException $failure): bool => $failure->getMessage() === 'courier.pem: No such file or directory');
});

it('tries no row again whose own text reads as a failure of the server', function (string $phrase) {
    [, $editor] = depot();
    config(['queue.default' => 'database']);
    Order::creating(fn (Order $order) => $order->setRawAttributes(['reference' => null] + $order->getAttributes()));
    import("Reference,Email,Note\nF-1,a@example.com,{$phrase}");
    work();

    expect(told($editor))->toMatchArray(['title' => 'Import finished', 'body' => '0 rows imported. 1 row failed.'])
        ->and(array_slice(failed($editor), 1))->toBe([['F-1', 'a@example.com', $phrase, 'Something went wrong with this row']]);
})->with(['Lost connection', 'database is locked']);

it('tries a row again where the cache that locks its record was away', function () {
    [, $editor] = depot();
    config(['queue.default' => 'database']);
    $store = new class extends ArrayStore
    {
        public bool $isAway = true;

        public function lock($name, $seconds = 0, $owner = null)
        {
            return $this->isAway ? throw new RuntimeException('read error on connection') : parent::lock($name, $seconds, $owner);
        }
    };
    app()->when(RowImport::class)->needs(Cache::class)->give(fn (): Repository => new Repository($store));
    import("Reference,Email\nF-1,a@example.com");
    work();
    expect(Order::query()->count())->toBe(0)->and($editor->notifications()->count())->toBe(0);
    $store->isAway = false;
    Date::setTestNow(now()->addMinutes(5));
    work();

    expect(Order::query()->sole()->reference)->toBe('F-1')->and(data_get(told($editor), 'body'))->toBe('1 row imported.');
});

it('stops where the panel or the server fails, and says so', function (Closure $break) {
    Event::fake([ImportEnded::class]);
    [, $editor] = depot();
    config(['queue.default' => 'database']);
    import("Reference,Email\nF-1,a@example.com\nF-2,b@example.com\nF-3,c@example.com");
    $break($editor);
    foreach (range(1, 4) as $try) {
        work();
        Date::setTestNow(now()->addMinutes(5));
    }
    expect(told($editor))->toMatchArray(['title' => 'Import stopped', 'status' => 'danger'])->and(data_get(told($editor), 'actions.0.label'))->toBe('Try again');
    // What another try goes on with.
    expect(Storage::disk('local')->allFiles())->toHaveCount(3);
    Event::assertDispatched(fn (ImportEnded $event): bool => $event->end === ImportEnd::Failed);
})->with([
    'the policy' => [fn (Editor $editor) => $editor->forceFill(['role' => 'freelancer'])->save()],
    'the tenant' => [fn (Editor $editor) => $editor->publications()->detach()],
    'a deadlock at each try' => [function (Editor $editor): void {
        OrderResource::$fails = 'c@example.com';
    }],
]);

/** @return TestResponse<Response> */
function resume(string $url): TestResponse
{
    return from('http://localhost/depot/forge/orders')->post($url, [], ['X-Inertia' => 'true', 'X-Inertia-Version' => version('depot')]);
}

it('goes on after the rows that it wrote', function () {
    [$publication, $editor] = depot();
    config(['queue.default' => 'database']);
    OrderResource::$fails = 'c@example.com';
    import("Reference,Email\nF-1,a@example.com\nF-2,b@example.com\nF-3,c@example.com\nF-4,d@example.com\nF-5,e@example.com");
    [$run] = runsOf();
    expect($run)->toMatchArray(['label' => 'Import Orders', 'records' => 5, 'isCancelled' => false, 'isWaiting' => true])->and($run)->not->toHaveKeys(['progress', 'notification']);
    workOnce();
    expect(runsOf()[0]['progress'])->toBe(40);
    while (! isset(runsOf()[0]['notification'])) {
        Date::setTestNow(now()->addMinutes(5));
        work();
    }
    $id = textOf($run['id']);
    [$stopped] = runsOf();
    $retryUrl = "/depot/forge/orders/imports/retry/{$id}";
    expect($stopped)->toMatchArray(['isCancelled' => false, 'notification' => told($editor)])->and($stopped)->not->toHaveKey('cancelUrl')
        ->and(data_get($stopped, 'notification.actions.0.runUrl'))->toBe($retryUrl)->and(Order::query()->count())->toBe(3);

    Order::query()->update(['note' => 'once']);
    OrderResource::$fails = null;
    resume($retryUrl)->assertRedirect('http://localhost/depot/forge/orders');
    expect(runsOf()[0])->toMatchArray(['id' => $id, 'isWaiting' => true])->and(runsOf()[0])->not->toHaveKeys(['progress', 'notification']);
    // A second click while it goes on starts nothing.
    resume($retryUrl);
    expect(DB::table('job_batches')->count())->toBe(2)->and(runsOf())->toHaveCount(1);
    $editor->notifications()->delete();
    work();
    expect(Order::query()->orderBy('reference')->pluck('note', 'reference')->all())->toBe(['F-1' => 'once', 'F-2' => 'once', 'F-3' => null, 'F-4' => null, 'F-5' => 'once'])
        ->and(told($editor))->toMatchArray(['title' => 'Import finished', 'body' => '5 rows imported.'])->and(Storage::disk('local')->allFiles())->toBe([]);
    assertDatabaseCount('halogen_import_rows', 0);

    resume($retryUrl);
    expect(toasted())->toMatchArray(['title' => "This import can't be resumed", 'status' => 'warning'])->and(Order::query()->count())->toBe(5)->and($publication->exists)->toBeTrue();
});

it('resumes the import of nobody else', function () {
    [$publication, $editor] = depot();
    config(['queue.default' => 'database']);
    OrderResource::$fails = 'a@example.com';
    import("Reference,Email\nF-1,a@example.com");
    foreach (range(1, 4) as $try) {
        work();
        Date::setTestNow(now()->addMinutes(5));
    }
    $url = textOf(data_get(told($editor), 'actions.0.runUrl'));
    resume('/depot/forge/orders/imports/retry/not-an-import')->assertNotFound();
    resume('/depot/forge/orders/imports/retry/01JQ0000000000000000000000')->assertNotFound();
    $other = Editor::query()->create(['name' => 'Eve', 'email' => 'eve@example.com', 'password' => 'secret-password', 'role' => 'admin']);
    $other->publications()->attach([$publication->id, publication('mill')->id]);
    switchTo($other);
    resume($url)->assertNotFound();
    switchTo($editor);
    $editor->forceFill(['role' => 'freelancer'])->save();
    resume($url)->assertForbidden();
    expect(DB::table('job_batches')->count())->toBe(1);

    // What somebody else wrote on the disk is no run.
    $editor->forceFill(['role' => 'admin'])->save();
    $manifest = array_find(Storage::disk('local')->allFiles(), fn (string $file): bool => str_ends_with($file, '/run'));
    Storage::disk('local')->put(textOf($manifest), serialize(['a']));
    resume($url);
    expect(toasted()['title'])->toBe("This import can't be resumed");
});

it('takes one import of a user into a list at a time, and drops one that its user cancels', function () {
    Event::fake([ImportEnded::class]);
    [$publication, $editor] = depot();
    config(['queue.default' => 'database']);
    import("Reference,Email\nF-1,a@example.com\nF-2,b@example.com\nF-3,c@example.com");
    import("Reference,Email\nF-8,h@example.com")->assertSessionHasErrors(['file' => 'Your last import is still running. Wait for it to finish.']);
    expect(DB::table('job_batches')->count())->toBe(1);
    // Another user's is beside it.
    $other = Editor::query()->create(['name' => 'Eve', 'email' => 'eve@example.com', 'password' => 'secret-password', 'role' => 'admin']);
    $other->publications()->attach($publication);
    switchTo($other);
    import("Reference,Email\nF-9,i@example.com")->assertSessionHasNoErrors();
    switchTo($editor);

    workOnce();
    send(textOf(runsOf()[0]['cancelUrl']), [], 'delete');
    expect(runsOf()[0])->toMatchArray(['isCancelled' => true])->and(runsOf()[0])->not->toHaveKey('notification');
    work();
    expect(runsOf()[0]['notification'] ?? null)->toMatchArray(['title' => 'Import cancelled', 'status' => 'warning']);
    expect(Order::query()->orderBy('reference')->pluck('reference')->all())->toBe(['F-1', 'F-2', 'F-9'])
        ->and($editor->notifications()->count())->toBe(0)->and(Storage::disk('local')->allFiles())->toBe([]);
    Event::assertDispatched(fn (ImportEnded $event): bool => $event->end === ImportEnd::Cancelled && $event->actor === $editor->id);
    import("Reference,Email\nF-8,h@example.com")->assertSessionHasNoErrors();
    work();
    expect(told($editor)['title'])->toBe('Import finished');
});

it('stops in the request on a connection that has no worker', function () {
    [, $editor] = depot();
    config(['queue.default' => 'sync']);
    OrderResource::$fails = 'a@example.com';
    import("Reference,Email\nF-1,a@example.com");
    expect(told($editor)['title'])->toBe('Import stopped');
    OrderResource::$fails = null;
    resume(textOf(data_get(told($editor), 'actions.0.runUrl')));
    expect(Order::query()->sole()->reference)->toBe('F-1');
});

it('writes related records to their owner alone', function () {
    [$publication, $editor] = depot();
    $issue = DepotIssue::query()->create(['publication_id' => $publication->id, 'title' => 'June']);
    import("reference,email\nF-1,a@example.com", list: "forge/issues/{$issue->id}/relations/orders");
    expect(Order::query()->sole()->only('issue_id', 'publication_id'))->toBe(['issue_id' => $issue->id, 'publication_id' => $publication->id]);

    $other = DepotIssue::query()->create(['publication_id' => publication('mill')->id, 'title' => 'June']);
    import("reference,email\nF-1,a@example.com", list: "forge/issues/{$other->id}/relations/orders")->assertNotFound();
    expect(data_get(told($editor), 'body'))->toBe('1 row imported.');
});

it('boots with what its queue needs', function () {
    DepotTestCase::assertPanelBoots('depot');
    MigratedTables::$paths = [];
    DB::statement('drop table halogen_import_rows');
    DB::statement('drop table job_batches');
    expect(fn () => DepotTestCase::assertPanelBoots('depot'))->toThrow('halogen-migrations');
});

it("resumes an import from the bell on another tenant's host", function () {
    tenantPanel(fn (Panel $panel) => $panel->path('quay')->tenantDomain('{tenant}.quay.test')->domain('quay.test')->databaseNotifications()
        ->resources([OrderResource::class, PackerResource::class]), 'quay');
    [$publication, $editor] = depot();
    $editor->publications()->attach(publication('mill'));
    config(['queue.default' => 'database']);
    OrderResource::$fails = 'a@example.com';
    $headers = ['X-Inertia' => 'true', 'X-Inertia-Version' => version('quay')];
    from('http://forge.quay.test/quay/orders')->post('http://forge.quay.test/quay/orders/imports', ['file' => UploadedFile::fake()->createWithContent('orders.csv', "Reference,Email\nF-1,a@example.com")], $headers)->assertRedirect();
    foreach (range(1, 4) as $try) {
        work();
        Date::setTestNow(now()->addMinutes(5));
    }
    $url = textOf(data_get(told($editor), 'actions.0.runUrl'));
    expect($url)->toStartWith('/quay/orders/imports/retry/');
    OrderResource::$fails = null;
    $retry = fn (string $at) => from('http://mill.quay.test/quay/orders')->post("http://mill.quay.test{$at}", [], $headers);

    $retry(Str::before($url, '?'))->assertNotFound();
    $retry(str_replace('=forge', '=nowhere', $url));
    expect(toasted()['status'])->toBe('danger');
    $retry($url)->assertRedirect('http://mill.quay.test/quay/orders')->assertInertiaFlashMissing('toasts');
    work();
    expect(Order::query()->sole()->publication_id)->toBe($publication->id);

    $editor->publications()->detach($publication);
    $retry($url);
    expect(toasted()['status'])->toBe('danger');
});

it('keeps the files of exports and imports on a public disk that the panel allows', function () {
    Storage::fake('public');
    config(['filesystems.disks.public.visibility' => 'public']);
    tenantPanel(fn (Panel $panel) => $panel->filesDisk('public')->allowPublicFilesDisk()->databaseNotifications()->resources([OrderResource::class, PackerResource::class]), 'quay');
    [$publication, $editor] = depot();
    $send = fn (string $at, array $input) => from('/quay/forge/orders')->post("/quay/forge/orders/{$at}", $input, ['X-Inertia' => 'true', 'X-Inertia-Version' => version('quay')])->assertRedirect('/quay/forge/orders');

    $send('imports', ['file' => UploadedFile::fake()->createWithContent('orders.csv', "Reference,Email\nF-1,a@example.com")]);
    work();
    expect(Order::query()->sole()->publication_id)->toBe($publication->id);
    $editor->notifications()->delete();
    $send('exports', ['format' => 'xlsx']);
    work();
    get(fileOf($editor))->assertOk();
    expect(Storage::disk('public')->allFiles())->not->toBe([])->and(Storage::disk('local')->allFiles())->toBe([]);

    Artisan::call('halogen:doctor', ['--json' => true]);
    $advice = "`allowPublicFilesDisk()` lets anyone with a link download the uploads, exports, failed import rows and actions' files.";
    /** @var array{panels: list<array{id: string, findings: list<string>}>} $report */
    $report = json_decode(Artisan::output(), true);
    $findings = array_column($report['panels'], 'findings', 'id');
    expect($findings['quay'])->toContain($advice)->and(implode($findings['quay']))->not->toContain('a public disk')
        ->and($findings['depot'])->not->toContain($advice);
});
