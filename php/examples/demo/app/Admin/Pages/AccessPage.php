<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use App\Models\User;
use Halogen\Action\Input;
use Halogen\Authorization\PanelAbilities;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\KeyValue;
use Halogen\RecordPage;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/**
 * An admin reads here what a role gives a colleague before changing it.
 *
 * @extends RecordPage<User, MemberAccess>
 */
final class AccessPage extends RecordPage
{
    protected string $data = MemberAccess::class;

    public function __construct(private readonly PanelAbilities $abilities) {}

    public function ability(): string
    {
        return 'viewAccess';
    }

    public function title(): string
    {
        return __('Access');
    }

    public function navigationIcon(): Icon
    {
        return Icon::ShieldCheck;
    }

    public function form(Columns $access): Form
    {
        return Form::make([
            KeyValue::make($access->abilities)
                ->label(__('What their role may do'))
                ->keyLabel(__('Ability'))
                ->valueLabel(__('Their role'))
                ->withoutAdding()
                ->withoutDeleting()
                ->withoutEditingKeys()
                ->withoutEditingValues(),
        ]);
    }

    public function mount(Model $member): Input
    {
        $abilities = [];
        foreach ($this->abilities->all() as $listed) {
            $abilities["{$listed->label} · {$listed->ability->name}"] = match ($this->abilities->allows($member, $listed)) {
                true => __('Allowed'),
                false => __('Denied'),
                null => __('Depends on the record'),
            };
        }
        ksort($abilities);

        return new MemberAccess($abilities);
    }
}
