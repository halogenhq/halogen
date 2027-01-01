<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Events\AccountDeleted;
use Halogen\Http\ActionStates;
use Halogen\Http\Answers;
use Halogen\Http\Catalog;
use Halogen\I18n\Words;
use Halogen\PanelDefinition;
use Halogen\Support\Dispatch;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\QueryException;
use Illuminate\Http\Request;
use LogicException;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

/** @internal */
final readonly class AccountDeletion
{
    public function __construct(private PanelDefinition $panel, private Answers $answers, private Impersonation $impersonation, private Request $request, private PersonalData $data) {}

    /** Why the user may not delete their account, or null where they may. */
    public function denial(Authenticatable $user): ?string
    {
        if ($this->impersonation->isActive($this->request)) {
            return Catalog::current()->message('auth.account_deletion.impersonating');
        }
        $ability = $this->panel->accounts->deletionAbility;
        $answer = $ability === null ? null : $this->answers->inspect($ability, $user instanceof Model ? $user : $user::class, $user, $this->panel);

        return $answer === null || $answer->allowed() ? null : ActionStates::reason($answer) ?? Words::text('This action is unauthorized.');
    }

    public function delete(Authenticatable $user): void
    {
        if (! $user instanceof Model) {
            throw new LogicException('The panel deletes the account of an Eloquent model alone, and '.$user::class.' is none.');
        }
        try {
            $user->getConnection()->transaction(function () use ($user): void {
                $held = $user->newQueryWithoutScopes()->whereKey($user->getKey())->lockForUpdate()->firstOrFail();
                $denial = $this->denial($held);
                if ($denial !== null) {
                    throw new AuthorizationException($denial);
                }
                if ($this->panel->accounts->onDeletion !== null) {
                    ($this->panel->accounts->onDeletion)($held);
                }
                $key = $held->getKey();
                if (is_int($key) || is_string($key)) {
                    $this->data->forget($held::class, $key);
                }
                if ($held->delete() !== true) {
                    throw new ConflictHttpException(Catalog::current()->message('resources.failed'));
                }
            });
        } catch (QueryException $refused) {
            throw str_starts_with((string) $refused->getCode(), '23') ? new ConflictHttpException(Catalog::current()->message('resources.in_use'), $refused) : $refused;
        }
        $id = $user->getAuthIdentifier();
        Dispatch::event(new AccountDeleted($this->panel->id, is_int($id) || is_string($id) ? $id : null, request()->ip()));
    }
}
