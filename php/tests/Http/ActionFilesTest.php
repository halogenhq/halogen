<?php

declare(strict_types=1);

use Halogen\Action\Definition;
use Halogen\Action\Item;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\DepotTestCase;
use Halogen\Tests\Fixtures\Depot\DepotIssue;
use Halogen\Tests\Fixtures\Depot\IssueOrders;
use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Tests\Fixtures\Depot\OrderResource;
use Halogen\Tests\Fixtures\Depot\OrderStatus;
use Halogen\Tests\Fixtures\Depot\PrintLabel;
use Halogen\Tests\Fixtures\Depot\PrintLabels;
use Halogen\Tests\Fixtures\Depot\ReadOrderPolicy;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\Facades\Storage;

use function Pest\Laravel\artisan;
use function Pest\Laravel\get;

uses(DepotTestCase::class);

beforeEach(fn () => config(['queue.default' => 'database']));

/** @param Item|class-string<PrintLabel> $action */
function labelsWith(Item|string $action): void
{
    $order = new Columns(Order::class);
    OrderResource::$table = fn (): Table => Table::make([TextColumn::make($order->reference)])->recordActions([$action])->toolbarActions([PrintLabels::class]);
}

/** @return array<string, mixed> The file that the page is told of. */
function handed(): array
{
    $file = Session::get('inertia.flash_data.file');
    Session::forget('inertia.flash_data');

    /** @var array<string, mixed> */
    return is_array($file) ? $file : throw new UnexpectedValueException('The page is told of no file.');
}

/** What the bell's last message opens. */
function offeredRun(Editor $editor): string
{
    return textOf(data_get(told($editor), 'actions.0.runUrl'));
}

it('opens the file of a run over the page that started it', function () {
    labelsWith(PrintLabel::using(fn (Definition $action): Definition => $action->openable()));
    [$publication] = depot();
    $order = order($publication, 'F-1');
    send("/depot/forge/orders/{$order->id}/actions/print-label", [])->assertRedirect('http://localhost/depot/forge/orders');
    $file = handed();

    expect($file)->toMatchArray(['name' => 'Nhãn F-1.pdf', 'type' => 'application/pdf', 'viewer' => 'pdf', 'size' => 12]);
    get(textOf($file['url']))->assertOk()->assertHeader('Content-Type', 'application/pdf');
    expect(get(textOf($file['downloadUrl']))->assertOk()->streamedContent())->toBe("%PDF-1.4\nF-1");
});

it('downloads the file of a run in a relation manager', function () {
    IssueOrders::$recordActions = [PrintLabel::class];
    [$publication] = depot();
    $issue = DepotIssue::query()->create(['publication_id' => $publication->id, 'title' => 'June']);
    $order = order($publication, 'F-1', ['issue_id' => $issue->id]);
    send("/depot/forge/issues/{$issue->id}/relations/orders/{$order->id}/actions/print-label", [], list: "forge/issues/{$issue->id}/edit")->assertRedirect("http://localhost/depot/forge/issues/{$issue->id}/edit");
    $file = handed();

    expect($file)->toMatchArray(['name' => 'Nhãn F-1.pdf'])->and($file)->not->toHaveKeys(['type', 'url', 'viewer']);
    get(textOf($file['downloadUrl']))->assertOk();
});

it('makes the file of the records that the user may take, and says which it left', function () {
    labelsWith(PrintLabel::class);
    [$publication] = depot();
    $orders = [order($publication, 'F-1'), order($publication, 'F-2', ['status' => OrderStatus::Sent])];
    $print = fn (Order ...$orders) => send('/depot/forge/orders/bulk-actions/print-labels', ['keys' => array_map(fn (Order $order): string => (string) $order->id, array_values($orders))])->assertRedirect();

    $print(...$orders);
    expect(Session::get('inertia.flash_data.toasts.0'))->toMatchArray(['status' => 'warning', 'title' => 'Print labels: done for 1, skipped 1'])
        ->and(get(textOf(handed()['downloadUrl']))->streamedContent())->toBe("%PDF-1.4\nF-1");

    $print($orders[0]);
    expect(Session::has('inertia.flash_data.toasts'))->toBeFalse()->and(handed())->toMatchArray(['viewer' => 'pdf']);

    $print($orders[1]);
    expect(Session::has('inertia.flash_data.file'))->toBeFalse()->and(toasted())->toMatchArray(['status' => 'danger', 'title' => 'Print labels: done for 0, skipped 1']);
});

it('offers the file of a queued run under the bell', function (Item $action, string $label, bool $opens) {
    labelsWith($action);
    [$publication, $editor] = depot();
    $order = order($publication, 'F-1');
    send("/depot/forge/orders/{$order->id}/actions/print-label", [])->assertRedirect();
    expect(Session::has('inertia.flash_data.file'))->toBeFalse()->and(Storage::disk('local')->allFiles())->toBe([]);
    work();
    expect(told($editor))->toMatchArray(['status' => 'success', 'title' => 'Print label finished'])
        ->and(data_get(told($editor), 'actions'))->toHaveCount(1)
        ->and(data_get(told($editor), 'actions.0'))->toMatchArray(['label' => $label, 'markAsRead' => true]);

    send(offeredRun($editor), [])->assertRedirect('http://localhost/depot/forge/orders');
    $file = handed();
    expect($file['name'])->toBe('Nhãn F-1.pdf')->and(isset($file['viewer']))->toBe($opens)
        ->and(get(textOf($file['downloadUrl']))->assertOk()->streamedContent())->toBe("%PDF-1.4\nF-1");
})->with([
    'to download' => [fn (): Item => PrintLabel::using(fn (Definition $action): Definition => $action->queued()), 'Download', false],
    'to open' => [fn (): Item => PrintLabel::using(fn (Definition $action): Definition => $action->openable()->queued()), 'Open', true],
]);

it('gives the file of a queued run to its user alone, while they reach the list', function () {
    labelsWith(PrintLabel::using(fn (Definition $action): Definition => $action->queued()));
    [$publication, $editor] = depot();
    $order = order($publication, 'F-1');
    send("/depot/forge/orders/{$order->id}/actions/print-label", []);
    work();
    $url = offeredRun($editor);
    $editor->publications()->attach(publication('mill'));

    depot();
    send($url, [])->assertNotFound();
    switchTo($editor);
    send(str_replace('/forge/', '/mill/', $url), [])->assertNotFound();
    send(str_replace('file=', 'file=x', $url), [])->assertNotFound();
    send('/depot/forge/queued-runs/files', [])->assertNotFound();
    // The run sent the order, which the action takes no more.
    $order->forceFill(['status' => OrderStatus::Sent])->save();
    send($url, [])->assertRedirect();
    handed();
    $editor->forceFill(['role' => 'guest'])->save();
    send($url, [])->assertForbidden();
});

it('gives the file of a run on one record while its user may view the record', function () {
    Gate::policy(Order::class, ReadOrderPolicy::class);
    labelsWith(PrintLabel::using(fn (Definition $action): Definition => $action->queued()));
    [$publication, $editor] = depot();
    $order = order($publication, 'F-1');
    send("/depot/forge/orders/{$order->id}/actions/print-label", []);
    work();
    $url = offeredRun($editor);

    $order->forceFill(['status' => OrderStatus::Sent])->save();
    send($url, [])->assertRedirect();
    handed();
    $order->forceFill(['is_gift' => true])->save();
    send($url, [])->assertForbidden();
    $order->delete();
    send($url, [])->assertNotFound();
});

it("keeps the file of a run for the panel's days alone", function () {
    labelsWith(PrintLabel::using(fn (Definition $action): Definition => $action->queued()));
    [$publication, $editor] = depot();
    $order = order($publication, 'F-1');
    send("/depot/forge/orders/{$order->id}/actions/print-label", []);
    work();
    $files = Storage::disk('local')->allFiles();
    expect($files)->toHaveCount(1)->and($files[0])->toMatch('~^halogen-files/depot/[0-9a-f]{64}/actions/[0-9A-Z]{26}\.pdf$~');

    Date::setTestNow(now()->addDays(2)->addMinute());
    touch(Storage::disk('local')->path($files[0]), now()->subDays(3)->getTimestamp());
    foreach ([1, 0] as $left) {
        send(offeredRun($editor), [])->assertRedirect();
        expect(Session::has('inertia.flash_data.file'))->toBeFalse()
            ->and(toasted())->toMatchArray(['status' => 'danger', 'title' => 'Files are kept for 2 days. Run it again for a new one.'])
            ->and(Storage::disk('local')->allFiles())->toHaveCount($left);
        artisan('halogen:prune');
    }
});
