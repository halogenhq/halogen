<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Resource;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Auth\Access\Response;

/**
 * A refusal of a resource's page, by the policy or by the panel's `authorizeUsing()` before it, with what the page asked.
 *
 * @internal
 */
final class ResourceRefusal extends AuthorizationException
{
    /** @param Resource<*> $resource */
    public function __construct(Response $answer, public readonly Resource $resource, public readonly string $ability)
    {
        parent::__construct($answer->message(), $answer->code());
        $this->setResponse($answer)->withStatus($answer->status());
    }
}
