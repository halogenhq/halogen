<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_signatures', function (Blueprint $table): void {
            $table->id();
            $table->morphs('record');
            $table->string('name');
            $table->string('signer');
            $table->string('method');
            $table->text('statement')->nullable();
            $table->string('disk');
            $table->string('path');
            $table->string('collected_by')->nullable();
            $table->timestamp('signed_at');
            $table->unique(['record_type', 'record_id', 'name']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('halogen_signatures');
    }
};
