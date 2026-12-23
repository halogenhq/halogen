<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Symfony\Component\HttpKernel\Exception\MethodNotAllowedHttpException;

/** @internal */
final class NotPostedController
{
    public function __invoke(): never
    {
        throw new MethodNotAllowedHttpException(['POST']);
    }
}
