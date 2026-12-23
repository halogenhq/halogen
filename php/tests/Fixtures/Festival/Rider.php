<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;

/**
 * @property int $id
 * @property int $gig_id
 * @property string $contact
 * @property list<array<string, mixed>> $needs
 * @property bool $signed
 */
#[Guarded([])]
#[UsePolicy(FestivalPolicy::class)]
final class Rider extends Model
{
    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['needs' => 'array', 'signed' => 'boolean'];
    }
}
