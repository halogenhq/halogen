<?php

declare(strict_types=1);

namespace Docs\Models;

use Illuminate\Database\Eloquent\Model;

/**
 * What a marketplace shows of a product. No table holds it.
 *
 * @property string $brand
 * @property string $name
 * @property string $title
 * @property string $summary
 * @property string $search_snippet
 */
final class Listing extends Model {}
