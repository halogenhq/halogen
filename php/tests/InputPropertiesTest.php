<?php

declare(strict_types=1);

use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Eloquent\Column;
use Halogen\Form\TextInput;
use Halogen\Tests\Fixtures\Models\Status;

final class Preferences implements Input
{
    public static int $made = 0;

    public string $name;

    public ?string $tagline = 'None';

    public Status $status = Status::Draft;

    public int $limit = 5;

    private string $kept = 'kept';

    /** @param array<string, mixed> $values */
    public function __construct(array $values = [])
    {
        self::$made += count($values);
    }

    public function kept(): string
    {
        return $this->kept;
    }
}

test('an input whose constructor needs nothing holds its public properties', function () {
    $input = InputClass::make(Preferences::class, ['name' => 'Anvil', 'tagline' => null, 'status' => 'published', 'limit' => '7', 'kept' => 'changed', 'made' => 3]);

    expect(InputClass::values($input))->toBe(['name' => 'Anvil', 'tagline' => null, 'status' => 'published', 'limit' => 7])
        ->and($input->kept())->toBe('kept')
        ->and(Preferences::$made)->toBe(0)
        ->and(InputClass::values(InputClass::make(Preferences::class, ['name' => 'Anvil'])))->toBe(['name' => 'Anvil', 'tagline' => null, 'status' => 'draft', 'limit' => 5])
        ->and(InputClass::decode(Preferences::class, ['limit' => 'many', 'name' => 'Anvil']))->toBeNull()
        ->and(InputClass::decode(Preferences::class, []))->toBeNull()
        ->and(InputClass::castOf(Preferences::class, 'limit'))->toBe('integer')
        ->and(InputClass::optional(Preferences::class))->toBe(['name' => false, 'tagline' => true, 'status' => true, 'limit' => true]);
});

test('a field that no public property holds is a problem', function () {
    $fields = [TextInput::make(new Column(Preferences::class, 'name')), TextInput::make(new Column(Preferences::class, 'kept'))];

    expect(InputClass::problems(Preferences::class, $fields, isMounted: true))->toBe(['[kept] is no public property of Preferences that a form may set.']);
});

test('the pairs of a key-value field fill an array', function () {
    $input = new class implements Input
    {
        /** @var array<string> */
        public array $names = [];
    };

    expect(InputClass::make($input::class, ['names' => (object) ['en' => 'Forge', '1' => 'One']])->names)->toBe(['en' => 'Forge', 1 => 'One']);
});
