<?php

declare(strict_types=1);

namespace Halogen\EmailTexts\Tests;

use Halogen\EmailTexts\EmailTextResource;

final class BrokenTextResource extends EmailTextResource
{
    protected string $email = Broken::class;
}
