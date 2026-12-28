<?php

declare(strict_types=1);

use Halogen\Export\FinishExport;
use Halogen\Runs\FinishAction;
use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Illuminate\Http\UploadedFile;
use Illuminate\Queue\Middleware\WithoutOverlapping;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Queue;
use Illuminate\Testing\TestResponse;
use OpenSpout\Common\Entity\Cell;
use OpenSpout\Common\Entity\Row;
use OpenSpout\Writer\XLSX\Writer;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\artisan;
use function Pest\Laravel\from;
use function Pest\Laravel\get;

/** @return array{Publication, Editor} */
function depot(string $role = 'admin', string $slug = 'forge'): array
{
    $publication = Publication::query()->where('slug', $slug)->first() ?? publication($slug);
    $editor = editor($publication);
    $editor->forceFill(['role' => $role])->save();
    switchTo($editor);

    return [$publication, $editor];
}

/** @param array<string, mixed> $attributes */
function order(Publication $publication, string $reference, array $attributes = []): Order
{
    return Order::query()->create(['publication_id' => $publication->id, 'reference' => $reference, 'email' => strtolower($reference).'@example.com', ...$attributes])->refresh();
}

/** @return list<string> The route keys of new orders. */
function orders(Publication $publication, int $count): array
{
    DB::table('orders')->insert(array_map(fn (int $at): array => ['publication_id' => $publication->id, 'reference' => "F-{$at}", 'email' => "f-{$at}@example.com"], range(1, $count)));

    return array_map(fn (mixed $id): string => is_scalar($id) ? (string) $id : '', array_values(DB::table('orders')->where('publication_id', $publication->id)->orderBy('id')->pluck('id')->all()));
}

/**
 * @param  array<mixed>  $asked
 * @return TestResponse<Response>
 */
function export(array $asked = [], string $list = 'forge/orders'): TestResponse
{
    return from("http://localhost/depot/{$list}")->json('POST', "/depot/{$list}/exports", $asked, ['Accept' => 'text/html', 'X-Inertia' => 'true', 'X-Inertia-Version' => version('depot')]);
}

/**
 * @param  TestResponse<Response>  $answer
 * @return list<list<string>> The rows of the file that the browser downloads next.
 */
function streamed(TestResponse $answer): array
{
    $url = (string) $answer->assertStatus(409)->headers->get('X-Inertia-Location');

    return rowsOf(get($url)->assertOk()->assertHeader('Content-Type', 'text/csv; charset=utf-8')->streamedContent());
}

/** @return list<list<string>> */
function rowsOf(string $csv): array
{
    expect($csv)->toStartWith("\u{FEFF}");
    $lines = array_filter(explode("\r\n", substr($csv, 3)), fn (string $line): bool => $line !== '');

    return array_values(array_map(fn (string $line): array => array_map(strval(...), str_getcsv($line, escape: '')), $lines));
}

/** What waits in the queue. The suite is past the memory that a worker of its own stops at. */
function work(): void
{
    artisan('queue:work', ['--stop-when-empty' => true, '--sleep' => 0, '--memory' => 4096]);
}

function workOnce(): void
{
    Artisan::call('queue:work', ['--once' => true, '--sleep' => 0, '--memory' => 4096]);
}

/**
 * A worker is killed as it runs the job that waits, whose lock it leaves.
 *
 * @param  class-string  $job
 */
function diesAtWork(string $job): void
{
    $command = unserialize(textOf(data_get(Queue::pop()?->payload(), 'data.command')));
    assert($command instanceof FinishExport || $command instanceof FinishAction);
    expect($command)->toBeInstanceOf($job);
    [$middleware] = $command->middleware();
    assert($middleware instanceof WithoutOverlapping);
    expect(Cache::lock($middleware->getLockKey($command), $middleware->expiresAfter)->get())->toBeTrue();
}

/** The next notification isn't stored. */
function failsToTell(): void
{
    $hasFailed = false;
    DB::connection()->beforeExecuting(function (string $query) use (&$hasFailed): void {
        if (! $hasFailed && str_starts_with($query, 'insert into') && str_contains($query, 'notifications')) {
            $hasFailed = true;
            throw new RuntimeException('The database went away.');
        }
    });
}

/** @return list<array<string, mixed>> */
function runsOf(string $page = '/depot/forge/orders'): array
{
    /** @var list<array<string, mixed>> */
    return data_get(wire(propsOf(get($page), 'ResourcesIndexProps')), 'queuedRuns') ?? [];
}

/** @return array<string, mixed> What the bell's last message says. */
function told(Editor $editor): array
{
    /** @var array<string, mixed> */
    return $editor->notifications()->latest('id')->sole()->data;
}

function fileOf(Editor $editor): string
{
    $url = data_get(told($editor), 'actions.0.url');

    return is_string($url) ? $url : '';
}

/**
 * @param  array<string, mixed>  $sent
 * @return TestResponse<Response>
 */
function send(string $path, array $sent = ['note' => 'Mind the glass'], string $method = 'post', string $list = 'forge/orders'): TestResponse
{
    $headers = ['X-Inertia' => 'true', 'X-Inertia-Version' => version('depot')];

    return from("http://localhost/depot/{$list}")->call($method, $path, $sent, server: ['HTTP_X_INERTIA' => 'true', 'HTTP_X_INERTIA_VERSION' => $headers['X-Inertia-Version']]);
}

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
