<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\PasswordConfirmation;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\AccountAccess;
use Halogen\Ai\TokenOffer;
use Halogen\Http\Catalog;
use Halogen\Http\MemberRecord;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\CreatedAccessToken;
use Halogen\Schema\Status;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Date;
use LogicException;

/** @internal */
final readonly class AccessTokenController
{
    public function __construct(private PanelDefinition $panel, private AccessTokens $tokens) {}

    public function store(Request $request, PasswordConfirmation $confirmation, TokenOffer $offer, AccountAccess $account): JsonResponse
    {
        /** @var array{name: string, scopes?: list<string>, resources?: list<string>, tenants?: list<string>, expiresInDays: int|string} $sent */
        $sent = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'scopes' => ['array', 'list'],
            'scopes.*' => ['string'],
            'resources' => ['array', 'list'],
            'resources.*' => ['string'],
            'tenants' => ['array', 'list'],
            'tenants.*' => ['string'],
            'expiresInDays' => ['required', 'integer'],
        ]);
        $grant = $offer->grant($sent['scopes'] ?? [], $sent['resources'] ?? [], $sent['tenants'] ?? []);
        $days = $offer->lifetime((int) $sent['expiresInDays']);
        $confirmation->check($request, ['new_token' => '1']);
        $created = $this->tokens->create($this->panel->id, $this->user(), trim($sent['name']), $grant, Date::now()->addDays($days));

        return new JsonResponse(new CreatedAccessToken($created->plainText, $account->token($created->token, $this->user()), $account->mcpUrl()), headers: ['Cache-Control' => 'no-store']);
    }

    public function destroy(Request $request): RedirectResponse
    {
        return $this->revoke($request, $this->user());
    }

    /** Of the user whose View page an admin opened. */
    public function destroyOf(Request $request, MemberRecord $member): RedirectResponse
    {
        return $this->revoke($request, $member->authorized());
    }

    private function revoke(Request $request, Authenticatable&Model $user): RedirectResponse
    {
        $id = $request->route('token');
        abort_unless(is_string($id) && $this->tokens->revoke($this->panel->id, $user, $id), 404);
        Notification::make(Catalog::current()->message('ai.tokens.revoked'))->status(Status::Success)->send();

        return redirect()->back(fallback: $this->panel->url());
    }

    private function user(): Authenticatable&Model
    {
        $user = Auth::user();

        return $user instanceof Model ? $user : throw new LogicException('Access tokens are of a user that Eloquent loads.');
    }
}
