<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\PageAction;
use Halogen\Tenancy\CurrentTenant;

/** @extends PageAction<NoInput> */
final class ClosePublication extends PageAction
{
    public function __construct(private readonly CurrentTenant $tenants) {}

    public function ability(): string
    {
        return 'run-publication';
    }

    public function definition(Definition $action): Definition
    {
        return $action;
    }

    public function handle(Input $input): null
    {
        $this->tenants->get()?->forceFill(['name' => 'Closed'])->save();

        return null;
    }
}
