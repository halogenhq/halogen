<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Illuminate\Database\Eloquent\Model;

class Seat extends Model
{
    /** @var array<mixed>|null */
    public static ?array $key = null;

    public function __construct(array $attributes = [])
    {
        $this->primaryKey = self::$key;
        parent::__construct($attributes);
    }
}
