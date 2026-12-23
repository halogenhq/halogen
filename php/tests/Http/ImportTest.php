<?php

declare(strict_types=1);

use Halogen\Events\ImportEnded;
use Halogen\Events\ImportStarted;
use Halogen\Tests\DepotTestCase;
use Halogen\Tests\Fixtures\Depot\DepotIssue;
use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Tests\Fixtures\Depot\OrderResource;
use Halogen\Tests\Fixtures\Depot\OrderStatus;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Storage;
use Illuminate\Testing\TestResponse;
use OpenSpout\Common\Entity\Cell;
use OpenSpout\Common\Entity\Cell\FormulaCell;
use OpenSpout\Common\Entity\Row;
use OpenSpout\Common\Entity\Style\Style;
use OpenSpout\Writer\XLSX\Writer;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\assertDatabaseCount;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\postJson;

uses(DepotTestCase::class);

/**
 * @param  array<string, mixed>  $input
 * @return TestResponse<Response>
 */
function import(string $file, array $input = [], string $list = 'forge/orders', string $name = 'orders.csv'): TestResponse
{
    return from("http://localhost/depot/{$list}")->post("/depot/{$list}/imports", ['file' => UploadedFile::fake()->createWithContent($name, $file), ...$input], ['X-Inertia' => 'true', 'X-Inertia-Version' => version('depot')]);
}

/** @param list<list<Cell|bool|DateTimeInterface|float|int|string>> $rows */
function workbook(array $rows): string
{
    $path = (string) tempnam(sys_get_temp_dir(), 'xlsx');
    $writer = new Writer;
    $writer->openToFile($path);
    foreach ($rows as $cells) {
        $writer->addRow(new Row(array_map(fn (mixed $cell): Cell => $cell instanceof Cell ? $cell : Cell::fromValue($cell), $cells)));
    }
    $writer->close();
    // As Excel keeps what each formula came to.
    $archive = new ZipArchive;
    $archive->open($path);
    $archive->addFromString('xl/worksheets/sheet1.xml', str_replace('<f>1+1</f>', '<f>1+1</f><v>2</v>', (string) $archive->getFromName('xl/worksheets/sheet1.xml')));
    $archive->close();

    return (string) file_get_contents($path);
}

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
    expect(rowsOf((string) $example->getContent())[1])->toBe(['F-1', 'ann@example.com', '', '', '', '', '']);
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
    expect(toasted())->toMatchArray(['title' => 'Import started', 'status' => 'info']);

    expect($kept->refresh()->only('reference', 'email', 'total', 'packer_id', 'tags', 'note', 'is_gift', 'cost'))
        ->toBe(['reference' => 'F-1', 'email' => 'new@example.com', 'total' => 1200, 'packer_id' => $editor->id, 'tags' => ['a', 'b'], 'note' => 'Fragile', 'is_gift' => false, 'cost' => 5]);
    $created = Order::query()->where('reference', 'F-3')->sole();
    expect($created->only('publication_id', 'note', 'is_gift', 'status'))->toBe(['publication_id' => $publication->id, 'note' => 'say "hi"; now', 'is_gift' => true, 'status' => OrderStatus::Open]);
    expect(Order::query()->pluck('reference')->sort()->values()->all())->toBe(['F-1', 'F-3', 'F-9'])
        ->and(told($editor))->toMatchArray(['title' => 'Import finished', 'body' => '2 rows imported. 3 rows failed.', 'status' => 'warning']);

    $rows = failed($editor);
    expect(array_column($rows, 0))->toBe(['order no.', 'F-2', 'F-9', 'F-4'])
        ->and($rows[1])->toBe(['F-2', "'=1+1@example.com", '7', 'Nobody else', '', '', '', '', 'No record matches "Nobody else" in the Packed by column.'])
        ->and(end($rows[2]))->toBe('It left the depot.')
        ->and(end($rows[3]))->toContain('email');
    assertDatabaseCount('halogen_import_rows', 0);
    expect(Storage::disk('local')->allFiles())->toHaveCount(1);
    Event::assertDispatched(fn (ImportStarted $event): bool => $event->rows === 5 && $event->actor === $editor->id && $event->resource === OrderResource::class);
    Event::assertDispatched(fn (ImportEnded $event): bool => [$event->written, $event->failed, $event->isStopped] === [2, 3, false]);

    // Nobody else has the file, and its user has it for the panel's days.
    $url = fileOf($editor);
    depot();
    get($url)->assertNotFound();
    switchTo($editor);
    Date::setTestNow(now()->addDays(3));
    get($url)->assertStatus(410);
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
    import("Email,Ref\nx@example.com,F-1\n", ['mapping' => ['email' => 'Email']])->assertSessionHasErrors(['mapping.reference' => 'Choose the file\'s column for Reference.']);
    import("Email,Ref\nx@example.com,F-1\n", ['mapping' => ['reference' => 'Gone']])->assertSessionHasErrors('mapping.reference');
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

it('refuses a file before it queues anything', function (string|array $file, string $error) {
    depot();
    import(contents($file))->assertSessionHasErrors(['file' => $error]);
    expect(Order::query()->count())->toBe(0)->and(Storage::disk('local')->allFiles())->toBe([]);
})->with([
    'a program' => ["MZ\x90\x00\x03\x00", "The file isn't a CSV file or an Excel workbook that can be read."],
    'a broken workbook' => ["PK\x03\x04nothing", "The file isn't a CSV file or an Excel workbook that can be read."],
    'an open quote' => ["Reference,Email\n\"F-1,a@example.com", "The file isn't a CSV file or an Excel workbook that can be read."],
    'a header alone' => ["Reference,Email\n", 'The file has no rows to import.'],
    'too many rows' => ["Reference,Email\n".str_repeat("F,a@example.com\n", 7), 'The file has more than 6 rows, the most that an import holds.'],
    'too many columns' => [str_repeat('a,', 201)."\nb", 'A row of the file has more than 200 columns.'],
    'a long cell' => ["Reference,Email\nF-1,".str_repeat('a', 33_000), 'A cell in row 2 of the file is too long.'],
    'too many rows of a workbook' => [[['Reference', 'Email'], ...array_fill(0, 7, ['F', 'a@example.com'])], 'The file has more than 6 rows, the most that an import holds.'],
]);

it('counts what a workbook unpacks to', function () {
    depot();
    OrderResource::$maxBytes = 20_000;
    $path = (string) tempnam(sys_get_temp_dir(), 'zip');
    $archive = new ZipArchive;
    $archive->open($path, ZipArchive::OVERWRITE);
    $archive->addFromString('xl/workbook.xml', str_repeat(' ', 1_000_000));
    $archive->close();
    import((string) file_get_contents($path))->assertSessionHasErrors(['file' => 'The workbook unpacks to more than 1 MB, the most that an import reads.']);
    import(str_repeat('a', 20_001))->assertSessionHasErrors(['file' => 'The file is larger than 1 MB, the most that an import reads.']);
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
    expect(told($editor))->toMatchArray(['title' => 'Import stopped', 'status' => 'danger'])->and(Storage::disk('local')->allFiles())->toBe([]);
    assertDatabaseCount('halogen_import_rows', 0);
    Event::assertDispatched(fn (ImportEnded $event): bool => $event->isStopped);
})->with([
    'the policy' => [fn (Editor $editor) => $editor->forceFill(['role' => 'freelancer'])->save()],
    'the tenant' => [fn (Editor $editor) => $editor->publications()->detach()],
    'a row' => [function (Editor $editor): void {
        OrderResource::$fails = 'c@example.com';
    }],
]);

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
    DB::statement('drop table halogen_import_rows');
    DB::statement('drop table job_batches');
    expect(fn () => DepotTestCase::assertPanelBoots('depot'))->toThrow('halogen-migrations');
});
