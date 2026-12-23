<?php

declare(strict_types=1);

namespace Halogen\Http\Pages;

use Halogen\Action\Input;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\RecordFormPage;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * @internal
 *
 * @extends FormPage<Input>
 */
final class SavedRecordPage extends FormPage implements OfRecord
{
    use HoldsRecord;

    /** @param RecordFormPage<Model, Input> $declared */
    public function __construct(private readonly RecordFormPage $declared)
    {
        $this->data = $declared->data();
    }

    public function submit(Input $data): ?Notification
    {
        return $this->declared->submit($this->record ?? throw new LogicException('The page has no record.'), $data);
    }

    public function submitAbility(): string
    {
        return $this->declared->submitAbility();
    }

    public function submitLabel(): ?string
    {
        return $this->declared->submitLabel();
    }
}
