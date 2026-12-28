<?php

declare(strict_types=1);

use Halogen\Tests\Fixtures\Harbor\Pier;
use Halogen\Tests\Fixtures\Harbor\PierResource;
use Halogen\Tests\HarborTestCase;
use Illuminate\Support\Facades\File;
use PHPUnit\Framework\ExpectationFailedException;

use function Pest\Laravel\actingAs;

uses(HarborTestCase::class);

it('tries every page and write of a resource, and what it refuses', function () {
    /** @var HarborTestCase $this */
    $piers = $this->panel('harbor')->resource(PierResource::class);
    [$admin, $visitor, $second] = [user('admin'), user('visitor', 'visitor@example.com'), user('admin', 'second@example.com')];
    $factory = fn (): Pier => Pier::create(['name' => 'North', 'berths' => 4]);

    $piers->assertWorks($admin, $factory, refusing: [$visitor]);
    // Each user's record, and the one that was created again.
    expect(Pier::query()->pluck('name')->all())->toBe(['North', 'North'])
        ->and(fn () => $piers->assertWorks($admin, $factory, refusing: [$second]))->toThrow(ExpectationFailedException::class, 'who may do everything')
        ->and(fn () => $piers->assertWorks($visitor, $factory))->toThrow(ExpectationFailedException::class, 'the policy denies them create, update, delete')
        ->and(fn () => $piers->assertWorks($admin, fn (): Pier => Pier::create(['name' => ''])))->toThrow(ExpectationFailedException::class, "an update with the edit page's values, which answered 303: The name field is required.");
});

it('keeps what a role sees of a resource in a file', function () {
    /** @var HarborTestCase $this */
    $path = base_path('tests/snapshots/piers.visitor.json');
    File::delete($path);
    actingAs(user('visitor'));
    $piers = $this->panel('harbor')->resource(PierResource::class);

    $ci = getenv('CI');
    try {
        putenv('CI=true');
        expect(fn () => $piers->assertSchemaSnapshot('visitor'))->toThrow(ExpectationFailedException::class, "doesn't exist");
        File::delete($path);
        putenv('CI=false');
        $piers->assertSchemaSnapshot('visitor');
    } finally {
        putenv($ci === false ? 'CI' : "CI={$ci}");
    }
    expect(json_decode(File::get($path), true))->toHaveKey('form.components.0.name', 'name')->toHaveKey('form.components.1.default', '[defaultUsing]');
    File::put($path, '{}');
    expect(fn () => $piers->assertSchemaSnapshot('visitor'))->toThrow(ExpectationFailedException::class, 'differed, and is written again');
    $piers->assertSchemaSnapshot('visitor');
    File::delete($path);
});
