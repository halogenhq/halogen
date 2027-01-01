<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Auth\Authenticatable;

/** Who sees the kept files of every record, and who emails and deletes them, as the application's gate answers. */
final readonly class DocumentsPolicy
{
    public function __construct(private Gate $gate) {}

    public function viewAny(Authenticatable $user): Response
    {
        return $this->gate->forUser($user)->inspect('viewDocuments');
    }

    public function view(Authenticatable $user): Response
    {
        return $this->viewAny($user);
    }

    public function email(Authenticatable $user): Response
    {
        return $this->manage($user);
    }

    public function delete(Authenticatable $user): Response
    {
        return $this->manage($user);
    }

    private function manage(Authenticatable $user): Response
    {
        $sees = $this->viewAny($user);

        return $sees->allowed() ? $this->gate->forUser($user)->inspect('manageDocuments') : $sees;
    }
}
