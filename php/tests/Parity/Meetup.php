<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Illuminate\Database\Eloquent\Model;

/**
 * The corpus's meetup. No table holds it.
 *
 * @property string $title
 * @property list<array{title: string, speaker: string}> $agenda
 */
final class Meetup extends Model
{
    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['agenda' => 'array'];
    }

    public function getMorphClass(): string
    {
        return 'meetup';
    }
}
