<?php

declare(strict_types=1);

namespace Halogen\Files;

use Closure;
use Illuminate\Container\Attributes\Scoped;
use LogicException;

/**
 * What the running action may take of the files that its modal's custom fields uploaded.
 *
 * @internal
 */
#[Scoped]
final class ModalUploads
{
    /** @var (Closure(string): WaitingUpload)|null Null where no such action runs. */
    private ?Closure $take = null;

    /**
     * @template TResult
     *
     * @param  Closure(string): WaitingUpload  $take  Finds the upload of a token.
     * @param  Closure(): TResult  $run
     * @return TResult
     */
    public function during(Closure $take, Closure $run): mixed
    {
        $outer = $this->take;
        $this->take = $take;
        try {
            return $run();
        } finally {
            $this->take = $outer;
        }
    }

    public function take(string $token): WaitingUpload
    {
        return ($this->take ?? throw new LogicException('Upload::take() takes a file that the running action\'s modal uploaded through a custom field with uploads(), and no such action runs here.'))($token);
    }
}
