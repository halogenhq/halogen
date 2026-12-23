<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Illuminate\Database\Eloquent\Relations\Pivot;

/** @property string $source */
final class SeriesTag extends Pivot
{
    protected $table = 'series_tag';
}
