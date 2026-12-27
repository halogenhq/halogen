<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Illuminate\Database\Eloquent\Model;

/**
 * A flag that the application defines, with how many stored values are on and off.
 *
 * @property string $id Its name, as a URL holds it.
 * @property string $name
 * @property list<string> $scopes What it can be on for.
 * @property FlagState $state
 * @property int|null $on Null where the store lists no values, or the flag has others.
 * @property int|null $off
 * @property bool $has_holders Whether it can be on for a record that the user picks.
 * @property bool $has_application Whether it can be on for the whole application.
 * @property bool $is_changeable
 */
final class Flag extends Model
{
    public $incrementing = false;

    protected $keyType = 'string';

    protected $guarded = [];

    /** Leaves a name such as `new-editor` as it is, and gives `App\Features\NewEditor` dots. */
    public static function idOf(string $name): string
    {
        $escaped = preg_replace_callback('/[^A-Za-z0-9_\\\\-]/', fn (array $found): string => sprintf('~%02X', ord($found[0])), $name);

        return str_replace('\\', '.', (string) $escaped);
    }

    /** How many values are stored, or null where the store can't tell. */
    public function stored(): ?int
    {
        return $this->on === null || $this->off === null ? null : $this->on + $this->off;
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return [
            'scopes' => 'array',
            'state' => FlagState::class,
            'on' => 'integer',
            'off' => 'integer',
            'has_holders' => 'boolean',
            'has_application' => 'boolean',
            'is_changeable' => 'boolean',
        ];
    }
}
