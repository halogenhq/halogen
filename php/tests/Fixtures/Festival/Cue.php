<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\Hidden;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;

/**
 * @property int $id
 * @property int $slot_id
 * @property string $name
 * @property string|null $pin
 */
#[Guarded([])]
#[Hidden(['pin'])]
#[UsePolicy(FestivalPolicy::class)]
final class Cue extends Model {}
