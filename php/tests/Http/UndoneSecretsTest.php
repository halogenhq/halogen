<?php

declare(strict_types=1);

use Halogen\Tests\CommunityTestCase;
use Halogen\Tests\Fixtures\Models\Member;
use Illuminate\Support\Facades\Hash;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;

uses(CommunityTestCase::class);

function hasDesksPassword(Member $member): bool
{
    $hash = $member->getRawOriginal('password');

    return is_string($hash) && Hash::check('by-the-desk', $hash);
}

function resetMember(string $plan): Member
{
    actingAs(user('editor'));
    $member = (new Member)->forceFill(['handle' => 'ada', 'email' => 'ada@example.com', 'password' => 'her-own', 'plan' => $plan]);
    $member->save();
    from('/community/members')->post("/community/members/{$member->id}/actions/reset-member", ['input' => []])->assertRedirect()->assertSessionHasNoErrors();
    expect(hasDesksPassword($member->refresh()))->toBeTrue();

    return $member;
}

it('takes back what a run changed beside a password', function () {
    $member = resetMember('pro');

    from('/community/members')->post(offeredByToast('undo'))->assertRedirect('/community/members');

    expect($member->refresh()->getAttribute('plan'))->toBe('pro')
        ->and(hasDesksPassword($member))->toBeTrue();
});

it('offers no undo of a password alone', function () {
    resetMember('free');

    expect(toasted())->toBe(['status' => 'success', 'title' => 'Reset.']);
});
