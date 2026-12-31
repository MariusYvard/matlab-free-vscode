"""Vary one voltage continuously and switch the second between samples."""
from joule063 import main


if __name__ == '__main__':
    main(stacked=True, alternating=True)
