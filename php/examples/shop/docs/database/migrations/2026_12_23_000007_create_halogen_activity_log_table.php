<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_activity_log', function (Blueprint $table): void {
            $table->ulid('id')->primary();
            $table->string('user_id')->nullable();
            $table->string('panel');
            $table->string('resource')->nullable();
            $table->string('record_key')->nullable();
            $table->text('record_title')->nullable();
            $table->string('event');
            $table->ulid('batch')->nullable()->index();
            $table->string('tenant')->nullable();
            $table->json('origin')->nullable();
            $table->json('changes');
            $table->ulid('restored_from')->nullable();
            $table->timestamp('created_at')->index();
            $table->index(['panel', 'resource', 'record_key'], 'halogen_activity_log_record_index');
            $table->index('user_id');
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('halogen_activity_log');
    }
};
