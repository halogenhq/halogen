<?php

declare(strict_types=1);

namespace Halogen\Authorization;

use Halogen\Support\AbilityName;

/** What a check of the panel's is called: the method of a policy, or an ability that `Gate::define()` names. */
final readonly class PolicyAbility
{
    /** @var string Such as `PostPolicy::update`, to save what a role may do by. */
    public string $name;

    /**
     * @param  string  $owner  The policy's class without its namespace, or `Gate` for an ability of the gate's own.
     * @param  string  $method  In snake case, such as `view_any`.
     * @param  bool  $takesRecord  Whether only a record tells what it allows.
     */
    public function __construct(public string $owner, public string $method, public bool $takesRecord = false)
    {
        $this->name = AbilityName::of($owner, $method);
    }
}
