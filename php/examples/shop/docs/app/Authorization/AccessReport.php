<?php

declare(strict_types=1);

namespace Docs\Authorization;

// #region users-and-access/authorization/3
use App\Models\User;
use Halogen\Authorization\PanelAbilities;
use Halogen\Authorization\PanelAbility;

final readonly class AccessReport
{
    public function __construct(private PanelAbilities $abilities) {}

    /** @return list<string> One line for each check of the panel, with what it allows the member. */
    public function of(User $member): array
    {
        return array_map(function (PanelAbility $listed) use ($member): string {
            $answer = match ($this->abilities->allows($member, $listed)) {
                true => 'allowed',
                false => 'denied',
                null => 'depends on the record',
            };

            return "{$listed->label}: {$listed->ability->name} {$answer}";
        }, $this->abilities->all());
    }
}
// #endregion users-and-access/authorization/3
