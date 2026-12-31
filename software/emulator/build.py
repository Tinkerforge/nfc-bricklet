#!/usr/bin/env python3

from pathlib import Path
import sys

EMULATOR_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(EMULATOR_DIR.parent / 'src' / 'bricklib2' / 'emulator'))

from virtual_bricklet import build

build(EMULATOR_DIR, 'XMC1302_Q024x0032', [
    'communication.c',
    'pn7150.c',
    'pn7150_cardemu.c',
    'pn7150_p2p.c',
    'pn7150_reader.c',
    'pn7150_simple.c',
    'bricklib2/protocols/tfp/tfp.c',
    'bricklib2/utility/communication_callback.c',
    'bricklib2/utility/crc16.c',
    'bricklib2/utility/led_flicker.c',
    'NfcLibrary/NdefLibrary/src/P2P_NDEF.c',
    'NfcLibrary/NdefLibrary/src/RW_NDEF.c',
    'NfcLibrary/NdefLibrary/src/RW_NDEF_MIFARE.c',
    'NfcLibrary/NdefLibrary/src/RW_NDEF_T1T.c',
    'NfcLibrary/NdefLibrary/src/RW_NDEF_T2T.c',
    'NfcLibrary/NdefLibrary/src/RW_NDEF_T3T.c',
    'NfcLibrary/NdefLibrary/src/RW_NDEF_T4T.c',
    'NfcLibrary/NdefLibrary/src/RW_NDEF_T5T.c',
    'NfcLibrary/NdefLibrary/src/T4T_NDEF_emu.c',
    'NfcLibrary/NxpNci/src/NxpNci.c',
], include_dirs=[
    'NfcLibrary/inc',
    'NfcLibrary/NdefLibrary/inc',
    'NfcLibrary/NxpNci/inc',
    'NfcLibrary/xmc_port',
], defines=[
    'RW_SUPPORT',
    'P2P_SUPPORT',
    'CARDEMU_SUPPORT',
    '__TIMESTAMP__="emulator"', # Keep the build reproducible
])
