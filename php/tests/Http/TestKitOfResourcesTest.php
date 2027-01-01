<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Export\Csv;
use Halogen\Testing\FakeExportFormat;
use Halogen\Tests\DepotTestCase;
use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Tests\Fixtures\Depot\OrderResource;
use PHPUnit\Framework\ExpectationFailedException;

uses(DepotTestCase::class);

it('reads the file of an export, and writes that of an import', function () {
    /** @var DepotTestCase $this */
    [$publication] = depot();
    [$first, $second] = [order($publication, 'F-1'), order($publication, 'F-2', ['note' => 'say "hi", now'])];
    $orders = $this->panel('depot', $publication)->resource(OrderResource::class);
    $order = new Columns(Order::class);

    expect($orders->sort($order->reference)->exportRows([$order->reference, $order->note]))->toBe([['Reference', 'Note'], ['F-1', ''], ['F-2', 'say "hi", now']])
        ->and($orders->exportRows(['reference'], records: [$second]))->toBe([['Reference'], ['F-2']])
        ->and($orders->exportRows(['reference'], except: [$second]))->toBe([['Reference'], ['F-1']])
        ->and($orders->search('F-1')->exportRows(['email'], options: ['mask' => true])[1])->toBe(['f**************'])
        ->and($orders->export(['secret'])->isRedirect())->toBeTrue();

    $orders->import("Ref,Email\nF-3,c@example.com", ['reference' => 'Ref'], ['gifts' => true])->assertSaved();
    expect(Order::query()->where('reference', 'F-3')->sole()->is_gift)->toBeTrue();
    $orders->import('Ref')->assertInvalid('file');
});

it('remembers the files that a fake format wrote', function () {
    /** @var DepotTestCase $this */
    [$publication] = depot();
    order($publication, 'F-1');
    OrderResource::$formats = [new Csv, $format = FakeExportFormat::make('json-lines', 'jsonl')];
    $orders = $this->panel('depot', $publication)->resource(OrderResource::class);

    $orders->exportRows();
    $format->assertNothingWritten();
    expect($orders->export(['reference', 'email'], format: 'json-lines')->assertDownload('orders.jsonl')->streamedContent())->toBe("{\"reference\":\"F-1\",\"email\":\"f-1@example.com\"}\n");
    $format->assertWrote(['reference', 'email'], 1);
    expect(fn () => $format->assertWrote(['email'], 1))->toThrow(ExpectationFailedException::class, 'The export format [json-lines] wrote no such file');
});

it('sends the form as its page opens it', function () {
    /** @var DepotTestCase $this */
    [$publication] = depot('editor');
    $order = order($publication, 'F-1', ['note' => 'Ring twice', 'cost' => 12]);
    $orders = $this->panel('depot', $publication)->resource(OrderResource::class);

    $opened = $orders->edit($order)->submitted();
    expect($opened)->toMatchArray(['reference' => 'F-1', 'note' => 'Ring twice'])
        ->and($opened)->not->toHaveKeys(['cost', '$version']);
    $orders->update($order, [...$opened, 'note' => 'Ring once'])->assertSaved();
    expect($order->refresh()->note)->toBe('Ring once')->and($order->cost)->toBe(12);
});

it('sends the defaults of a create form', function () {
    /** @var DepotTestCase $this */
    [$publication] = depot();
    $orders = $this->panel('depot', $publication)->resource(OrderResource::class);

    $opened = $orders->create()->submitted();
    expect($opened)->toBe(['status' => 'open', 'total' => 0, 'is_gift' => false, 'tags' => []]);
    $orders->store([...$opened, 'reference' => 'F-9', 'email' => 'i@example.com'])->assertSaved();
});
