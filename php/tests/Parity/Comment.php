<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;

/**
 * What the corpus's trends count. No table holds it.
 *
 * @property Carbon|null $created_at
 */
final class Comment extends Model {}
