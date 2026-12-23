<?php

declare(strict_types=1);

namespace Halogen\Records;

use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\HttpException;

/**
 * The program's token lacks a scope, which the answer names.
 *
 * @internal
 */
final class InsufficientScope extends HttpException
{
    public function __construct(public readonly string $scope)
    {
        parent::__construct(Response::HTTP_FORBIDDEN, "The credential doesn't grant `{$scope}`: ask for a token that does.");
    }
}
