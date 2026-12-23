<?php

declare(strict_types=1);

namespace Halogen\Api;

use Illuminate\Container\Attributes\RouteParameter;
use Symfony\Component\HttpKernel\Exception\MethodNotAllowedHttpException;

/** @internal */
final class NotAllowedController
{
    public function __invoke(#[RouteParameter('allowed')] string $allowed): never
    {
        throw new MethodNotAllowedHttpException(explode(', ', $allowed));
    }
}
