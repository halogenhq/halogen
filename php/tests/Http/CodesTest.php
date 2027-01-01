<?php

declare(strict_types=1);

use Halogen\Declarations;
use Halogen\Eloquent\Column;
use Halogen\Form\Select;
use Halogen\InvalidDeclarations;
use Halogen\Schema\CodeKind;
use Halogen\Support\Codes;
use Halogen\Tests\CommunityTestCase;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Fixtures\Admin\PlaceResource;
use Halogen\Tests\Fixtures\Models\Place;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(CommunityTestCase::class);

afterEach(fn () => PlaceResource::$select = null);

it('takes the codes that a select offers', function (array $case) {
    /** @var array{kind: string, only?: list<string>, preferred?: list<string>, default?: string, defaultFunc?: string, boots?: bool, takes?: list<string>, refuses?: list<string>} $case */
    PlaceResource::$select = function (Column $code) use ($case): Select {
        /** @var Column<Place, string> $code */
        $select = match ($case['kind']) {
            'timeZone' => Select::timeZone($code),
            'country' => Select::country($code),
            'currency' => Select::currency($code),
            'language' => Select::language($code),
            default => throw new LogicException($case['kind']),
        };
        isset($case['only']) && $select->only(...$case['only']);
        isset($case['preferred']) && $select->preferred(...$case['preferred']);
        isset($case['default']) && $select->default($case['default']);
        isset($case['defaultFunc']) && $select->defaultUsing(fn (): string => $case['defaultFunc']);

        return $select;
    };
    $check = fn () => app(Declarations::class)->check([new PlaceResource]);
    if (($case['boots'] ?? true) === false) {
        expect($check)->toThrow(InvalidDeclarations::class);

        return;
    }
    $check();
    actingAs(user('admin'));
    $refused = $case['refuses'] ?? [];

    foreach ($case['takes'] ?? [] as $code) {
        postJson('/community/places', ['code' => $code])->assertRedirect();
        $place = Place::query()->latest('id')->firstOrFail();
        expect($place->code)->toBe($code);
        $place->newQuery()->update(['code' => 'before']);
        patchJson("/community/places/{$place->id}", ['code' => $code])->assertRedirect();
        expect($place->refresh()->code)->toBe($code);
    }
    $count = Place::query()->count();
    $place = Place::query()->firstOrFail();
    foreach ($refused as $code) {
        postJson('/community/places', ['code' => $code])->assertOnlyJsonValidationErrors('code');
        patchJson("/community/places/{$place->id}", ['code' => $code])->assertOnlyJsonValidationErrors('code');
    }
    expect(Place::query()->count())->toBe($count);

    $default = $case['default'] ?? $case['defaultFunc'] ?? null;
    $left = postJson('/community/places');
    if ($default === null || in_array($default, $refused, true)) {
        $left->assertOnlyJsonValidationErrors('code');
    } else {
        $left->assertRedirect();
        expect(Place::query()->latest('id')->firstOrFail()->code)->toBe($default);
    }
})->with(function (): iterable {
    /** @var array{cases: list<array{name: string}>} $vectors */
    $vectors = json_decode((string) file_get_contents(Contract::root().'/conformance/vectors/code-cases.json'), true, flags: JSON_THROW_ON_ERROR);
    foreach ($vectors['cases'] as $case) {
        yield $case['name'] => [$case];
    }
});

it('shows a code that is named twice once', function () {
    $source = new Codes(CodeKind::Country)->only(['VN', 'SG', 'VN'])->preferred(['SG', 'SG'])->source();

    expect($source->codes)->toBe(['VN', 'SG'])->and($source->preferred)->toBe(['SG']);
});
