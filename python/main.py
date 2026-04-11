from fastapi import FastAPI
from pydantic import BaseModel ## declare how should data travel(structure of req, res)
from typing import List

def test(first_name : str, last_name : str) :
    first_name.capitalize()
    print(first_name + " " + last_name)

fisr_name = "firs_name"
fisr_name.capitalize()
test(fisr_name, "fuck")