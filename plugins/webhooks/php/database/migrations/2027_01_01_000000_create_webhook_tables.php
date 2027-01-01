<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_webhook_endpoints', function (Blueprint $table): void {
            $table->id();
            $table->string('tenant')->nullable()->index();
            $table->string('name');
            $table->text('url');
            $table->json('events');
            $table->text('secret');
            $table->boolean('is_active')->default(true);
            $table->unsignedBigInteger('failures')->default(0);
            $table->timestamp('failing_since')->nullable();
            $table->timestamp('disabled_at')->nullable();
            $table->timestamps();
        });
        Schema::create('halogen_webhook_deliveries', function (Blueprint $table): void {
            $table->uuid('id')->primary();
            $table->foreignId('endpoint_id')->constrained('halogen_webhook_endpoints')->cascadeOnDelete();
            $table->string('event');
            // The body as it is signed and sent, whose keys a JSON column would put in an order of its own.
            $table->longText('payload');
            $table->string('status');
            $table->unsignedBigInteger('attempts')->default(0);
            $table->integer('response_status')->nullable();
            $table->timestamp('created_at')->index();
            $table->timestamp('finished_at')->nullable();
            $table->index(['endpoint_id', 'created_at']);
            $table->index(['status', 'created_at']);
        });
        Schema::create('halogen_webhook_attempts', function (Blueprint $table): void {
            $table->id();
            $table->foreignUuid('delivery_id')->constrained('halogen_webhook_deliveries')->cascadeOnDelete();
            $table->unsignedBigInteger('number');
            $table->integer('response_status')->nullable();
            $table->text('response_body')->nullable();
            $table->text('error')->nullable();
            $table->unsignedBigInteger('duration_ms');
            $table->timestamp('created_at');
            $table->index(['delivery_id', 'number']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('halogen_webhook_attempts');
        Schema::dropIfExists('halogen_webhook_deliveries');
        Schema::dropIfExists('halogen_webhook_endpoints');
    }
};
