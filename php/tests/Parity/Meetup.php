<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Illuminate\Database\Eloquent\Model;

/**
 * The corpus's meetup. No table holds it.
 *
 * @property string $title
 */
final class Meetup extends Model
{
    public function getMorphClass(): string
    {
        return 'meetup';
    }
}
