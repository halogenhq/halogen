<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Catalog;

use Halogen\Action\ActionResult;
use Halogen\Action\PageAction;
use Halogen\Notification;
use Halogen\Tests\Fixtures\Academy\Course;

final class Certify extends PageAction
{
    public function ability(): string
    {
        return 'update';
    }

    public function abilityModel(): string
    {
        return Course::class;
    }

    public function handle(): ActionResult
    {
        $course = request()->route('course');
        assert(is_string($course));

        return ActionResult::notify(Notification::make("Certified {$course}"));
    }
}
