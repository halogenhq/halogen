<?php

declare(strict_types=1);

namespace Halogen\Assistant;

/**
 * What the model reads of a call that it made.
 *
 * @internal
 */
final readonly class CallResult
{
    private const string EMPTIED = '{"error":"emptied","message":"This result belongs to an earlier answer and was emptied. Call the tool again to read it."}';

    private const string UNFINISHED = '{"error":"unfinished","message":"The answer ended before this call ran."}';

    /** @param string $output In JSON. */
    public function __construct(public string $id, public string $name, public string $output, public bool $hasFailed = false) {}

    public static function read(Fields $result): self
    {
        return new self($result->text('id'), $result->text('name'), $result->text('output'), $result->flag('failed'));
    }

    public static function unfinished(ToolTurn $call): self
    {
        return new self($call->id, $call->name, self::UNFINISHED, true);
    }

    public function emptied(): self
    {
        return new self($this->id, $this->name, self::EMPTIED, $this->hasFailed);
    }

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return ['id' => $this->id, 'name' => $this->name, 'output' => $this->output, ...($this->hasFailed ? ['failed' => true] : [])];
    }
}
