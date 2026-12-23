<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Trash;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\SoftDeletes;

/**
 * The corpus's post in a resource that keeps the deleted ones. No table holds it.
 *
 * @property string $title
 */
#[UsePolicy(PostPolicy::class)]
final class Post extends Model
{
    use SoftDeletes;
}
