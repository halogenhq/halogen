<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Kiosk;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Fail;

/** @extends BulkAction<Flyer> */
final class ReprintSelected extends BulkAction
{
    public function __construct(private readonly FlyerStore $flyers) {}

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->requiresVersion();
    }

    public function handle(Flyer $flyer): void
    {
        $flyer->title !== 'Jammed' || throw new Fail('The press jammed.');
        $printed = clone $flyer;
        $printed->copies += 100;
        $this->flyers->update($flyer->name, $printed, $this->flyers->version($flyer));
    }
}
