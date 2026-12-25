<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Halogen\Action\Input;

/** The roles to give, and those to take. */
final readonly class RolesInput implements Input
{
    /**
     * @param  list<string>  $give
     * @param  list<string>  $take
     */
    public function __construct(public array $give = [], public array $take = []) {}
}
