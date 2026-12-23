<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Models;

use Halogen\Tests\Fixtures\Policies\MemberPolicy;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;

#[UsePolicy(MemberPolicy::class)]
class Place extends Model {}
