<?php

declare(strict_types=1);

use Halogen\Tests\DepotTestCase;
use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Tests\Fixtures\Depot\OrderResource;
use Illuminate\Support\Facades\Storage;

use function Pest\Laravel\from;
use function Pest\Laravel\get;

uses(DepotTestCase::class);

it('exports and imports nothing of another tenant', function () {
    /** @var DepotTestCase $this */
    [$forge, $editor] = depot();
    $mill = publication('mill');
    $editor->publications()->attach($mill);
    [$own, $theirs] = [order($forge, 'F-1'), order($mill, 'M-1')];
    $this->panel('depot', $forge)->resource(OrderResource::class)->assertTenantIsolation($theirs);

    expect(streamed(export(['columns' => ['reference']])))->toBe([['Reference'], ['F-1']])
        ->and(streamed(export(['columns' => ['reference'], 'keys' => [(string) $own->id, (string) $theirs->id]])))->toBe([['Reference'], ['F-1']]);
    import("reference,email\nM-1,taken@example.com\n");
    expect($theirs->refresh()->email)->toBe('m-1@example.com')
        ->and(Order::query()->where('reference', 'M-1')->pluck('publication_id')->all())->toBe([$mill->id, $forge->id]);
});

it("answers a tenant's files and links under that tenant alone", function () {
    [$forge, $editor] = depot();
    $editor->publications()->attach(publication('mill'));
    order($forge, 'F-1');

    $stream = (string) export()->assertStatus(409)->headers->get('X-Inertia-Location');
    // Its signature covers the tenant.
    get(str_replace('/forge/', '/mill/', $stream))->assertForbidden();
    get($stream)->assertOk();

    export(['format' => 'xlsx']);
    work();
    $file = fileOf($editor);
    get(str_replace('/forge/', '/mill/', $file))->assertNotFound();
    get($file)->assertOk();

    $editor->notifications()->delete();
    import("reference,email\nF-2,no address\n");
    work();
    $failures = fileOf($editor);
    expect($failures)->toContain('/failures');
    get(str_replace('/forge/', '/mill/', $failures))->assertNotFound();
    from('/depot/mill/orders')->post(str_replace(['/forge/', '/failures'], ['/mill/', ''], (string) preg_replace('~imports/(\w+)/failures~', 'imports/retry/$1', $failures)))->assertNotFound();
    get($failures)->assertOk();
    expect(Storage::disk('local')->allFiles())->not->toBe([]);
});
